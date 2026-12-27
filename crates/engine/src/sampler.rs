use crate::*;
use std::{collections::HashMap, sync::Arc, time::Instant};
use sysinfo::{
    CpuRefreshKind, Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind,
};

pub struct Sampler {
    sys: System,
    net: Networks,
    drives: Disks,
    last: Instant,
    prev: Option<(u64, u64)>,
    pdh: native::Counters,
    iteration: u64,
    machine: Arc<str>,
    names: HashMap<Key, (Arc<str>, Arc<str>)>,
}
impl Sampler {
    pub fn start() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_specifics(CpuRefreshKind::everything());
        let machine = format!(
            "{}   /   {}   /   {} physical cores",
            System::long_os_version().unwrap_or_default(),
            sys.cpus().first().map(|c| c.brand()).unwrap_or_default(),
            System::physical_core_count().unwrap_or_default()
        )
        .into();
        Self {
            sys,
            net: Networks::new_with_refreshed_list(),
            drives: Disks::new_with_refreshed_list(),
            last: Instant::now(),
            prev: native::times(),
            pdh: native::Counters::start(),
            iteration: 0,
            machine,
            names: HashMap::new(),
        }
    }
    pub fn sample(&mut self) -> Sample {
        let sys = &mut self.sys;
        let first = self.iteration == 0;
        sys.refresh_memory();
        sys.refresh_cpu_specifics(CpuRefreshKind::everything());
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_disk_usage()
                .with_exe(UpdateKind::OnlyIfNotSet),
        );
        self.net.refresh(true);
        if self.iteration.is_multiple_of(30) && !first {
            self.drives.refresh(true)
        }
        self.iteration += 1;
        let dt = self.last.elapsed().as_secs_f64().max(0.001);
        self.last = Instant::now();
        let cur = native::times();
        let cpu = self.prev.zip(cur).and_then(|((i, t), (ii, tt))| {
            let d = tt.checked_sub(t)?;
            (d > 0 && !first)
                .then(|| (100. - 100. * ii.saturating_sub(i) as f32 / d as f32).clamp(0., 100.))
        });
        self.prev = cur;
        let mut s = Sample {
            at: now(),
            cpu,
            cores: if first {
                vec![]
            } else {
                sys.cpus().iter().map(|c| c.cpu_usage()).collect()
            },
            mhz: sys.cpus().first().map_or(0, |c| c.frequency()),
            used: sys.used_memory(),
            available: sys.available_memory(),
            total: sys.total_memory(),
            uptime: System::uptime(),
            machine: self.machine.clone(),
            ..Default::default()
        };
        native::system(&mut s);
        let gpu = self.pdh.read(&mut s);
        let rate = |v: u64| (v as f64 / dt).round() as u64;
        for (name, a) in &self.net {
            if !name.to_ascii_lowercase().contains("loopback") && !first {
                s.adapters
                    .push((name.clone(), rate(a.received()), rate(a.transmitted())))
            }
        }
        if !s.adapters.is_empty() {
            s.down = Some(s.adapters.iter().map(|a| a.1).sum());
            s.up = Some(s.adapters.iter().map(|a| a.2).sum())
        }
        for d in &self.drives {
            s.drives.push((
                format!(
                    "{} {}  ·  {:?}",
                    d.mount_point().display(),
                    d.name().to_string_lossy(),
                    d.kind()
                ),
                d.available_space(),
                d.total_space(),
            ))
        }
        let (win, hung) = native::windows();
        let n = sys.cpus().len().max(1) as f32;
        let mut names = HashMap::with_capacity(sys.processes().len());
        for (pid, p) in sys.processes() {
            let pid = pid.as_u32();
            if pid == 0 {
                continue;
            }
            let id = (pid, native::creation(pid).unwrap_or(0));
            let cached = self.names.remove(&id);
            let prior = cached.is_some() && !first;
            let (name, path) = cached.unwrap_or_else(|| {
                (
                    Arc::from(p.name().to_string_lossy().as_ref()),
                    Arc::from(
                        p.exe()
                            .map(|e| e.to_string_lossy())
                            .unwrap_or_default()
                            .as_ref(),
                    ),
                )
            });
            names.insert(id, (name.clone(), path.clone()));
            let d = p.disk_usage();
            s.rows.push(Process {
                id,
                parent: p.parent().map_or(0, |p| p.as_u32()),
                name,
                path,
                cpu: (prior && id.1 != 0).then(|| (p.cpu_usage() / n).clamp(0., 100.)),
                ram: p.memory(),
                read: (prior && id.1 != 0).then(|| rate(d.read_bytes)),
                write: (prior && id.1 != 0).then(|| rate(d.written_bytes)),
                gpu: gpu.get(&pid).copied(),
                runtime: p.run_time(),
                cpu_ms: p.accumulated_cpu_time(),
                window: win.contains(&pid),
                hung: hung.contains(&pid),
            });
        }
        self.names = names;
        s.rows.sort_unstable_by_key(|p| p.id);
        s
    }
}
