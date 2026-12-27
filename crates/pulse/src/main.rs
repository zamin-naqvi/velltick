mod job;
use serde::{Deserialize, Serialize};
use std::{env, fs, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Serialize, Deserialize, Debug, Default)]
struct Report {
    program: String,
    workload: String,
    cores: usize,
    wall_ms: u64,
    cpu_ms: u64,
    peak_commit: u64,
    read: u64,
    written: u64,
    processes: u32,
    background_cpu_ms: Option<u64>,
    exit: i32,
}
impl Report {
    fn metrics(&self) -> [(&'static str, u64); 6] {
        [
            ("Elapsed (ms)", self.wall_ms),
            ("CPU time (ms)", self.cpu_ms),
            ("Peak commit (bytes)", self.peak_commit),
            ("I/O read (bytes)", self.read),
            ("I/O written (bytes)", self.written),
            ("Processes", self.processes as u64),
        ]
    }
    fn load(path: &str) -> Result<Self> {
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }
    fn markdown(&self, a: Option<&Report>) -> String {
        use std::fmt::Write;
        let mut out = format!(
            "## Velltick workload · {}\n\n{} logical CPUs · exit {}\n\n",
            self.program, self.cores, self.exit
        );
        if let Some(a) = a {
            if a.workload != self.workload || a.cores != self.cores || a.exit != self.exit {
                out.push_str("> Warning — workload, exit status or CPU count differs.\n\n")
            }
            out.push_str("| Metric | Baseline | Current | Change |\n|---|---:|---:|---:|\n");
            for ((label, x), (_, y)) in a.metrics().into_iter().zip(self.metrics()) {
                let change = if x == 0 {
                    "n/a".into()
                } else {
                    format!("{:+.1}%", 100. * (y as f64 / x as f64 - 1.))
                };
                let _ = writeln!(out, "| {label} | {x} | {y} | {change} |");
            }
        } else {
            out.push_str("| Metric | Measured |\n|---|---:|\n");
            for (label, x) in self.metrics() {
                let _ = writeln!(out, "| {label} | {x} |");
            }
        }
        let _ = writeln!(
            out,
            "\nOther CPU time (rough estimate, ms) · {}. Energy unavailable. I/O includes non-disk operations. Check power mode, caches and background work before attributing differences.",
            self.background_cpu_ms
                .map_or("Unavailable".into(), |x| x.to_string())
        );
        out
    }
}
fn arg<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter()
        .position(|x| x == key)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}
fn execute() -> Result<u8> {
    let a: Vec<String> = env::args().skip(1).collect();
    match a.first().map(String::as_str){
Some("run")=>{
let i=a.iter().position(|x|x=="--").ok_or("Missing -- before command")?;
let opts=&a[..i];let cmd=&a[i+1..];if cmd.is_empty(){return Err("Supply a command".into())}
let budget=|k|arg(opts,k).map(str::parse::<u64>).transpose();
let wall=budget("--max-ms")?;let mem=budget("--max-mib")?;let cpu=budget("--max-cpu-ms")?;
let r=job::run(cmd)?;
fs::write(arg(opts,"--out").unwrap_or("pulse.json"),serde_json::to_vec_pretty(&r)?)?;
println!("{}",r.markdown(None));
if r.exit!=0{return Ok(1)}
if wall.is_some_and(|v|r.wall_ms>v)||mem.is_some_and(|v|r.peak_commit>v.saturating_mul(1048576))||cpu.is_some_and(|v|r.cpu_ms>v){eprintln!("Workload exceeded its budget");return Ok(2)}
},
Some("compare") if a.len()==3=>println!("{}",Report::load(&a[2])?.markdown(Some(&Report::load(&a[1])?))),
Some("report")=>println!("{}",Report::load(arg(&a,"--input").unwrap_or("pulse.json"))?.markdown(None)),
_=>return Err("pulse run [--out file] [--max-ms N] [--max-cpu-ms N] [--max-mib N] -- command ...\npulse compare baseline.json current.json\npulse report [--input file] --format markdown".into())
}
    Ok(0)
}
fn main() -> ExitCode {
    match execute() {
        Ok(n) => n.into(),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
#[test]
fn regression() {
    let mut a = Report {
        wall_ms: 100,
        ..Default::default()
    };
    let b = Report {
        wall_ms: 110,
        ..Default::default()
    };
    assert!(b.markdown(Some(&a)).contains("+10.0%"));
    a.cores = 4;
    assert!(b.markdown(Some(&a)).contains("Warning"))
}
