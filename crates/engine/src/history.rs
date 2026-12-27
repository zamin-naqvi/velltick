use crate::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::Arc,
};
pub type Frame = Arc<Sample>;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Incident {
    pub trigger: i64,
    pub samples: Vec<Frame>,
}
impl Incident {
    /// Export a numeric projection only. Do not serialize names, PIDs, paths or labels.
    pub fn redacted(&self) -> serde_json::Value {
        let mut ids = HashMap::new();
        let mut samples = vec![];
        for s in &self.samples {
            let mut rows = vec![];
            for p in &s.rows {
                let next = ids.len() + 1;
                let id = *ids.entry(p.id).or_insert(next);
                rows.push(serde_json::json!([
                    id,
                    p.cpu,
                    p.ram,
                    p.io(),
                    p.gpu,
                    p.hung,
                    p.id.0 == s.foreground
                ]))
            }
            samples.push(serde_json::json!({"t":s.at-self.trigger,"cpu":s.cpu,"ram":s.metric(1),"gpu":s.gpu,"disk":s.disk,"down":s.down,"up":s.up,"rows":rows}));
        }
        serde_json::json!({"velltick":1,"samples":samples})
    }
}
#[derive(Default)]
pub struct Recorder {
    pub ring: VecDeque<Frame>,
    pub capture: Option<Incident>,
    pub last: Option<Incident>,
    pub receipts: VecDeque<Receipt>,
    sessions: HashMap<Key, Receipt>,
}
#[derive(Default, Clone)]
pub struct Receipt {
    pub name: Arc<str>,
    pub first: i64,
    pub end: i64,
    pub peak: u64,
    pub sum: f32,
    pub n: u64,
}
impl Recorder {
    pub fn trigger(&mut self, at: i64) {
        if self.capture.is_none() {
            self.capture = Some(Incident {
                trigger: at,
                samples: self
                    .ring
                    .iter()
                    .filter(|s| s.at >= at - 60000)
                    .cloned()
                    .collect(),
            })
        }
    }
    pub fn push(&mut self, s: Frame, retention: i64, receipts: bool) -> bool {
        let mut done = false;
        if let Some(c) = &mut self.capture {
            c.samples.push(s.clone());
            if s.at - c.trigger >= 15000 || c.samples.len() >= 160 {
                self.last = self.capture.take();
                done = true;
            }
        }
        if receipts {
            for p in &s.rows {
                let r = self.sessions.entry(p.id).or_insert_with(|| Receipt {
                    name: p.name.clone(),
                    first: s.at,
                    ..Default::default()
                });
                r.end = s.at;
                r.peak = r.peak.max(p.ram);
                if let Some(c) = p.cpu {
                    r.sum += c;
                    r.n += 1
                }
            }
            self.sessions.retain(|_, r| {
                if r.end != s.at {
                    self.receipts.push_front(r.clone());
                    false
                } else {
                    true
                }
            });
            self.receipts.truncate(256)
        } else {
            self.sessions.clear();
            self.receipts.clear()
        }
        self.ring.push_back(s.clone());
        let limit = (400_000 / s.rows.len().max(1)).clamp(16, 1800);
        while self.ring.len() > limit
            || self
                .ring
                .front()
                .is_some_and(|f| f.at < s.at - retention * 1000)
        {
            self.ring.pop_front();
        }
        done
    }
}
#[derive(Default, Debug)]
pub struct Delta {
    pub name: String,
    pub before: usize,
    pub after: usize,
    pub ram: i64,
    pub cpu: Option<f32>,
}
pub fn compare(a: &Sample, b: &Sample) -> Vec<Delta> {
    let mut groups = BTreeMap::new();
    for (s, sign) in [(a, -1), (b, 1)] {
        for p in &s.rows {
            let d = groups
                .entry(p.name.to_lowercase())
                .or_insert_with(|| Delta {
                    name: p.name.to_string(),
                    cpu: Some(0.),
                    ..Default::default()
                });
            if sign > 0 {
                d.after += 1
            } else {
                d.before += 1
            }
            d.ram += sign * p.ram as i64;
            d.cpu = d.cpu.zip(p.cpu).map(|(x, y)| x + sign as f32 * y);
        }
    }
    let mut v: Vec<_> = groups.into_values().collect();
    v.sort_by_key(|d| std::cmp::Reverse(d.ram.unsigned_abs()));
    v
}
pub struct Spike {
    pub start: i64,
    pub end: i64,
    pub peak: Frame,
    pub metric: usize,
}
pub fn spikes(samples: &[Frame], metric: usize, threshold: f32) -> Vec<Spike> {
    let mut out = vec![];
    let mut active: Option<Spike> = None;
    for s in samples {
        if active
            .as_ref()
            .is_some_and(|x| s.at - x.end > 6500 || s.at <= x.end)
            && let Some(x) = active.take()
        {
            out.push(x)
        }
        if s.metric(metric).is_some_and(|v| v >= threshold) {
            let x = active.get_or_insert_with(|| Spike {
                start: s.at,
                end: s.at,
                peak: s.clone(),
                metric,
            });
            x.end = s.at;
            if s.metric(metric) > x.peak.metric(metric) {
                x.peak = s.clone()
            }
        } else if let Some(x) = active.take() {
            out.push(x)
        }
    }
    if let Some(x) = active {
        out.push(x)
    }
    out
}
pub fn diagnose(frames: &[Frame]) -> Vec<String> {
    let mut findings = vec![];
    let Some(s) = frames.last() else {
        return findings;
    };
    for (m, threshold, tip) in [
        (
            0,
            85.,
            "Foreground work may stall. Review the busiest apps or defer large builds.",
        ),
        (
            1,
            85.,
            "Windows may need to page memory. Save work and close unused applications.",
        ),
        (
            2,
            90.,
            "Rendering may stall. Try reducing graphics workload.",
        ),
        (
            3,
            90.,
            "Storage requests may queue. Check ongoing copies and scans.",
        ),
    ] {
        if let Some(x) = spikes(frames, m, threshold).last()
            && x.end == s.at
            && x.end - x.start >= 5000
        {
            findings.push(format!("{} since {}   /   {} s above {}%   /   peak {}. {} Sustained use observed, cause uncertain.",METRICS[m],time(x.start),(x.end-x.start)/1000,threshold,value(m,x.peak.metric(m)),tip));
        }
    }
    for p in s.rows.iter().filter(|p| p.hung) {
        findings.push(format!("{} at {} stopped responding to window messages. A busy app may recover. Wait before closing to avoid losing work.",p.name,time(s.at)))
    }
    for (name, free, total) in &s.drives {
        if *total > 0 && *free < total / 10 {
            findings.push(format!(
                "{} at {} has {} free of {}. Low space can interrupt writes. Review large files.",
                name,
                time(s.at),
                bytes(*free),
                bytes(*total)
            ))
        }
    }
    if frames.len() > 15 {
        for p in s.rows.iter().filter(|p| p.ram > 256 * 1024 * 1024) {
            let Some(old) = frames.first().and_then(|f| f.find(p.id)) else {
                continue;
            };
            if p.ram > old.ram + 128 * 1024 * 1024
                && s.at - frames[0].at >= 60000
                && frames.windows(2).all(|w| {
                    w[0].find(p.id)
                        .zip(w[1].find(p.id))
                        .is_some_and(|(a, b)| b.ram >= a.ram)
                })
            {
                findings.push(format!("{} grew from {} to {} since {}. Sustained growth may reduce available memory. Repeat at idle to check for a leak. Caching can look similar.",p.name,bytes(old.ram),bytes(p.ram),time(frames[0].at)))
            }
        }
    }
    findings
}
