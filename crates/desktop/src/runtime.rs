use super::*;
use serde::{Deserialize, Serialize};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: usize,
    pub page: usize,
    pub collapsed: bool,
    pub compact: bool,
    pub reduced: bool,
    pub interval: u64,
    pub retention: i64,
    pub range: i64,
    pub metric: usize,
    pub favorites: Vec<String>,
    pub receipts: bool,
    pub alert: bool,
    pub threshold: f32,
    pub seconds: i64,
    pub mini: [bool; 7],
    pub hotkey: u32,
    pub columns: [bool; 7],
    pub name_width: f32,
    pub tray: bool,
    pub persist: bool,
    pub archive: bool,
    pub budget_name: String,
    pub budget_mib: u64,
    pub preset: usize,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: 1,
            page: 0,
            collapsed: false,
            compact: false,
            reduced: false,
            interval: 1000,
            retention: 300,
            range: 60,
            metric: 0,
            favorites: vec![],
            receipts: false,
            alert: false,
            threshold: 90.,
            seconds: 15,
            mini: [true, true, true, false, true, false, true],
            hotkey: 66,
            columns: [true, true, true, true, true, true, true],
            name_width: 230.,
            tray: false,
            persist: false,
            archive: false,
            budget_name: String::new(),
            budget_mib: 2048,
            preset: 0,
        }
    }
}
impl Prefs {
    pub fn load() -> Self {
        std::fs::read(destination().join("settings.json"))
            .ok()
            .and_then(|x| serde_json::from_slice::<Self>(&x).ok())
            .filter(Self::valid)
            .unwrap_or_default()
    }
    pub fn valid(&self) -> bool {
        self.page < PAGES.len()
            && self.metric < 7
            && self.theme < 3
            && self.preset < 8
            && (500..=5000).contains(&self.interval)
            && (60..=1800).contains(&self.retention)
            && (30..=1800).contains(&self.range)
            && (65..=90).contains(&self.hotkey)
            && (120.0..=500.0).contains(&self.name_width)
            && self.mini.iter().any(|x| *x)
            && self.favorites.len() < 1000
            && self.budget_name.len() <= 512
            && (1..=1048576).contains(&self.budget_mib)
            && self.favorites.iter().all(|n| n.len() <= 512)
            && (1..=120).contains(&self.seconds)
            && (20.0..=100.).contains(&self.threshold)
    }
    pub fn store(&self) -> std::io::Result<String> {
        save("settings.json", &serde_json::to_vec_pretty(self)?)
    }
}
#[derive(Default)]
pub struct Shared {
    pub rec: Recorder,
    pub minutes: std::collections::VecDeque<archive::Point>,
    pub prefs: Prefs,
    pub message: String,
    pub command: Option<usize>,
    pub mini: bool,
    pub minimized: bool,
    pub ready: bool,
}
pub struct Worker {
    pub state: Arc<Mutex<Shared>>,
    quit: Arc<AtomicBool>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.quit.store(true, Ordering::Relaxed)
    }
}
pub fn read_file<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    let p = destination().join(name);
    if p.metadata().ok()?.len() > 96 * 1024 * 1024 {
        return None;
    }
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}
impl Worker {
    pub fn launch(ctx: Context, p: Prefs) -> Self {
        let state = Arc::new(Mutex::new(Shared {
            prefs: p.clone(),
            ..Default::default()
        }));
        let quit = Arc::new(AtomicBool::new(false));
        let worker = Self {
            state: state.clone(),
            quit: quit.clone(),
        };
        crate::shell::start(ctx.clone(), state.clone(), quit.clone());
        std::thread::spawn(move || {
            if p.persist
                && let Some(inc) = read_file("incident.json")
            {
                state.lock().unwrap().rec.last = Some(inc)
            }
            let mut source = Sampler::start();
            let mut high = None;
            let mut cooldown = 0;
            let mut budget_cooldown = 0;
            let mut loaded = false;
            let demo = std::env::args().any(|a| a == "--demo");
            loop {
                let start = std::time::Instant::now();
                if quit.load(Ordering::Relaxed) {
                    break;
                }
                let mut data = source.sample();
                // Demonstration captures keep live timings but conceal other software identities.
                if demo {
                    for p in &mut data.rows {
                        if p.id.0 != std::process::id() {
                            p.name = format!("Process {}", p.id.0).into();
                            p.path = "".into();
                        }
                    }
                }
                let sample = Arc::new(data);
                let (interval, persist) = {
                    let mut shared = state.lock().unwrap();
                    let prefs = shared.prefs.clone();
                    if prefs.archive {
                        if !loaded {
                            shared.minutes =
                                archive::Point::load(sample.at).unwrap_or_default().into();
                            loaded = true;
                        }
                        if shared
                            .minutes
                            .back()
                            .is_none_or(|p| p.at / 60000 != sample.at / 60000)
                        {
                            let point = archive::Point::from_sample(&sample);
                            if let Err(e) = point.write() {
                                shared.message = e.to_string()
                            }
                            shared.minutes.push_back(point);
                            while shared.minutes.len() > 10080 {
                                shared.minutes.pop_front();
                            }
                        }
                    }
                    if sample.at > budget_cooldown && !prefs.budget_name.trim().is_empty() {
                        let used = sample
                            .rows
                            .iter()
                            .filter(|p| p.name.eq_ignore_ascii_case(prefs.budget_name.trim()))
                            .map(|p| p.ram)
                            .sum::<u64>();
                        if used > prefs.budget_mib.saturating_mul(1048576) {
                            budget_cooldown = sample.at + 60000;
                            shared.message = format!(
                                "{} uses {} · over {} MiB budget",
                                prefs.budget_name,
                                bytes(used),
                                prefs.budget_mib
                            );
                            ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(
                                egui::UserAttentionType::Informational,
                            ));
                        }
                    }
                    let done = shared
                        .rec
                        .push(sample.clone(), prefs.retention, prefs.receipts);
                    if done {
                        shared.message = "Black Box complete   ·   Open History to inspect".into()
                    }
                    if prefs.alert && sample.cpu.is_some_and(|c| c >= prefs.threshold) {
                        let t = high.get_or_insert(sample.at);
                        if sample.at - *t >= prefs.seconds * 1000 && sample.at > cooldown {
                            cooldown = sample.at + 60000;
                            shared.message = format!(
                                "CPU above {:.0}% for {} s",
                                prefs.threshold, prefs.seconds
                            );
                            ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(
                                egui::UserAttentionType::Informational,
                            ));
                        }
                    } else {
                        high = None
                    }
                    let delay = if shared.minimized && shared.rec.capture.is_none() && !shared.mini
                    {
                        prefs.interval.max(2000)
                    } else {
                        prefs.interval
                    };
                    (
                        delay,
                        if done && prefs.persist {
                            shared.rec.last.clone()
                        } else {
                            None
                        },
                    )
                };
                ctx.request_repaint();
                if let Some(inc) = persist
                    && let Err(e) = serde_json::to_vec(&inc)
                        .map_err(std::io::Error::other)
                        .and_then(|data| save("incident.json", &data))
                {
                    state.lock().unwrap().message = e.to_string()
                }
                std::thread::sleep(Duration::from_millis(interval).saturating_sub(start.elapsed()))
            }
        });
        worker
    }
}

#[test]
fn settings_round_trip() {
    let mut p = Prefs::default();
    let text = serde_json::to_string(&p).unwrap();
    let decoded: Prefs = serde_json::from_str(&text).unwrap();
    assert!(decoded.valid());
    p.metric = usize::MAX;
    assert!(!p.valid());
}
