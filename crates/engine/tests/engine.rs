use std::sync::Arc;
use velltick_engine::*;
fn sample(t: i64, c: f32) -> Frame {
    Arc::new(Sample {
        at: t * 1000,
        cpu: Some(c),
        total: 1000,
        used: 200,
        ..Default::default()
    })
}
fn row(pid: u32, stamp: u64, ram: u64) -> Process {
    Process {
        id: (pid, stamp),
        name: "private-person.exe".into(),
        path: "C:/Users/Secret/private.exe".into(),
        ram,
        cpu: Some(12.),
        ..Default::default()
    }
}
#[test]
fn incident_covers_available_window() {
    let mut rec = Recorder::default();
    for t in 0..=90 {
        rec.push(sample(t, 4.), 120, false);
    }
    rec.trigger(90000);
    rec.trigger(94000);
    for t in 91..=105 {
        assert_eq!(rec.push(sample(t, 7.), 120, false), t == 105)
    }
    let inc = rec.last.unwrap();
    assert_eq!(inc.trigger, 90000);
    assert_eq!(inc.samples.len(), 76);
    assert_eq!(inc.samples[0].at, 30000);
    assert_eq!(inc.samples.last().unwrap().at, 105000)
}
#[test]
fn short_recordings_do_not_fill_missing_data() {
    let mut r = Recorder::default();
    r.trigger(0);
    r.push(sample(17, 1.), 60, false);
    assert_eq!(r.last.unwrap().samples.len(), 1)
}
#[test]
fn gaps_split_spikes() {
    let frames = [
        sample(1, 90.),
        sample(2, 98.),
        sample(3, 4.),
        sample(4, 92.),
        sample(21, 99.),
    ];
    let x = spikes(&frames, 0, 85.);
    assert_eq!(x.len(), 3);
    assert_eq!(x[0].end - x[0].start, 1000);
    assert_eq!(x[0].peak.cpu, Some(98.));
    assert!(diagnose(&frames).is_empty())
}
#[test]
fn sustained_not_transient() {
    let frames = (0..=6).map(|t| sample(t, 92.)).collect::<Vec<_>>();
    assert_eq!(diagnose(&frames).len(), 1);
    assert!(diagnose(&frames[..4]).is_empty());
}
#[test]
fn change_by_name() {
    let mut a = Sample::default();
    a.rows.push(row(5, 42, 20));
    let mut b = a.clone();
    b.rows.push(row(10, 48, 80));
    let d = &compare(&a, &b)[0];
    assert_eq!((d.before, d.after, d.ram, d.cpu), (1, 2, 80, Some(12.)));
    assert_eq!(compare(&b, &a)[0].ram, -80)
}
#[test]
fn redaction_distinguishes_pid_reuse() {
    let mut a = Sample {
        at: 123456789,
        foreground: 6321,
        ..Default::default()
    };
    a.rows.push(row(6321, 55, 100));
    let mut b = a.clone();
    b.rows[0].id.1 = 56;
    let i = Incident {
        trigger: a.at,
        samples: vec![Arc::new(a), Arc::new(b)],
    };
    let v = i.redacted();
    let text = v.to_string();
    for token in ["Secret", "private", "6321", "123456789", "Users"] {
        assert!(!text.contains(token))
    }
    assert_ne!(v["samples"][0]["rows"][0][0], v["samples"][1]["rows"][0][0]);
    assert!(v["samples"][0]["gpu"].is_null());
}
#[test]
fn receipt_boundaries() {
    let mut r = Recorder::default();
    let mut a = Sample::default();
    a.rows.push(row(22, 5, 123));
    r.push(Arc::new(a), 60, true);
    r.push(sample(3, 5.), 60, true);
    assert_eq!(r.receipts[0].peak, 123);
    r.push(sample(4, 5.), 60, false);
    assert!(r.receipts.is_empty())
}
#[test]
fn protected_targets_refused() {
    for id in [(4, 123), (std::process::id(), 1), (500, 0)] {
        assert!(native::change(id, native::Action::End).is_err())
    }
}
#[test]
fn ring_bounded() {
    let mut r = Recorder::default();
    for i in 0..5000 {
        r.push(sample(i, 50.), 60, false);
    }
    assert_eq!(r.ring.len(), 61)
}
#[test]
fn live_sampling() {
    let mut sampler = Sampler::start();
    let first = sampler.sample();
    std::thread::sleep(std::time::Duration::from_millis(300));
    let s = sampler.sample();
    assert!(s.total >= s.used && s.used > 0);
    assert!(s.cpu.is_some_and(|v| (0.0..=100.).contains(&v)));
    assert!(s.at > first.at);
    assert!(
        s.rows
            .iter()
            .any(|p| p.id.0 == std::process::id() && p.id.1 > 0)
    );
}
