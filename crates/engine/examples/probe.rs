use velltick_engine::*;
fn main() {
    let mut system = Sampler::start();
    for _ in 0..4 {
        let start = std::time::Instant::now();
        let s = system.sample();
        println!(
            "{:?}  {}  {} processes, {} apps, {} threads, {} handles, {} cores, {:?}, {:?}, {:?}, {:?}, {:?}, {:?}  RAM {}, CPU leader {:?} / {} us",
            s.machine,
            time(s.at),
            s.rows.len(),
            s.rows.iter().filter(|p| p.window).count(),
            s.threads,
            s.handles,
            s.cores.len(),
            s.cpu,
            s.gpu,
            s.disk,
            s.down,
            s.up,
            s.charge,
            bytes(s.used),
            s.top().map(|p| p.cpu),
            start.elapsed().as_micros()
        );
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
