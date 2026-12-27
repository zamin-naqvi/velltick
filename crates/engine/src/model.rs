use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
pub type Key = (u32, u64);
pub const MIB: f64 = 1048576.;
pub fn time(ms: i64) -> String {
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|t| t.format("%H:%M:%S").to_string())
        .unwrap_or_default()
}
pub fn now() -> i64 {
    Local::now().timestamp_millis()
}
pub fn bytes(n: u64) -> String {
    let mut x = n as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if x < 1024. || unit == "TB" {
            return format!("{x:.1} {unit}");
        }
        x /= 1024.;
    }
    unreachable!()
}
pub fn duration(s: u64) -> String {
    format!("{}h {:02}m {:02}s", s / 3600, s / 60 % 60, s % 60)
}
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Process {
    pub id: Key,
    pub parent: u32,
    pub name: Arc<str>,
    pub cpu: Option<f32>,
    pub ram: u64,
    pub read: Option<u64>,
    pub write: Option<u64>,
    pub gpu: Option<f32>,
    pub runtime: u64,
    pub cpu_ms: u64,
    pub hung: bool,
    pub window: bool,
    #[serde(skip)]
    pub path: Arc<str>,
}
impl Process {
    pub fn io(&self) -> Option<u64> {
        Some(self.read?.saturating_add(self.write?))
    }
    pub fn group(&self) -> &str {
        match self.name.to_lowercase().trim_end_matches(".exe") {
            "cargo" | "rustc" | "rust-analyzer" | "rustdoc" | "rustup" | "clippy-driver" => {
                "Rust & Cargo"
            }
            "studio64" | "studio" | "adb" | "emulator" => "Android Studio",
            "gradle" | "gradlew" => "Gradle",
            "code" | "code-insiders" => "VS Code",
            "devenv" | "msbuild" | "vctip" | "cl" | "dotnet" => "Visual Studio & .NET",
            "node" | "npm" | "npx" => "Node.js",
            "com.docker.backend" | "docker desktop" | "docker" => "Docker",
            "java" | "javaw" | "javac" => "Java",
            "python" | "pythonw" | "py" => "Python",
            "chrome" | "brave" | "firefox" | "msedge" | "vivaldi" => "Browsers",
            _ => &self.name,
        }
    }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Sample {
    pub at: i64,
    pub cpu: Option<f32>,
    pub cores: Vec<f32>,
    pub mhz: u64,
    pub used: u64,
    pub total: u64,
    pub available: u64,
    pub gpu: Option<f32>,
    pub vram: Option<u64>,
    pub disk: Option<f32>,
    pub read: Option<u64>,
    pub write: Option<u64>,
    pub down: Option<u64>,
    pub up: Option<u64>,
    pub charge: Option<u8>,
    pub plugged: Option<bool>,
    pub remaining: Option<u32>,
    pub foreground: u32,
    pub uptime: u64,
    pub threads: u32,
    pub handles: u32,
    pub commit: u64,
    pub cache: u64,
    pub paged: u64,
    pub nonpaged: u64,
    pub rows: Vec<Process>,
    #[serde(skip)]
    pub adapters: Vec<(String, u64, u64)>,
    #[serde(skip)]
    pub drives: Vec<(String, u64, u64)>,
    #[serde(skip)]
    pub machine: Arc<str>,
}
pub const METRICS: [&str; 7] = [
    "CPU", "Memory", "GPU", "Disk", "Download", "Upload", "Battery",
];
pub fn value(m: usize, v: Option<f32>) -> String {
    v.map(|v| {
        if matches!(m, 4 | 5) {
            format!("{}/s", bytes(v as u64))
        } else {
            format!("{v:.1}%")
        }
    })
    .unwrap_or_else(|| "Unavailable".into())
}
impl Sample {
    pub fn metric(&self, m: usize) -> Option<f32> {
        match m {
            0 => self.cpu,
            1 => (self.total > 0).then(|| self.used as f32 / self.total as f32 * 100.),
            2 => self.gpu,
            3 => self.disk,
            4 => self.down.map(|x| x as f32),
            5 => self.up.map(|x| x as f32),
            6 => self.charge.map(f32::from),
            _ => None,
        }
    }
    pub fn find(&self, k: Key) -> Option<&Process> {
        self.rows.iter().find(|p| p.id == k)
    }
    pub fn top(&self) -> Option<&Process> {
        self.rows
            .iter()
            .filter(|p| p.cpu.is_some_and(|c| c > 0.))
            .max_by(|a, b| {
                a.cpu
                    .unwrap_or_default()
                    .total_cmp(&b.cpu.unwrap_or_default())
            })
    }
}
pub fn destination() -> std::path::PathBuf {
    std::env::var_os("VELLTICK_HOME")
        .map(Into::into)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
                .join("Velltick")
        })
}
pub fn save(name: &str, data: &[u8]) -> std::io::Result<String> {
    let dir = destination();
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(name);
    std::fs::write(&file, data)?;
    Ok(file.display().to_string())
}
