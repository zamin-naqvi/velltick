<p align="center">
  <img src="assets/mark.svg" width="72" height="72" alt="">
</p>

<h1 align="center">Velltick</h1>

<p align="center">
  A native Windows performance monitor with a rewindable process timeline.
</p>

<p align="center">
  <a href="#getting-started">Getting started</a> ·
  <a href="#incident-recording">Incident recording</a> ·
  <a href="#workload-profiling">CLI</a> ·
  <a href="docs/BENCHMARKS.md">Benchmarks</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

![Velltick showing CPU utilization, individual logical processors and live system metrics](docs/performance.png)

Velltick keeps a rolling record of CPU, memory, GPU, disk and network activity. When a slowdown passes before you can inspect it, press **Ctrl + Shift + B** to save up to **60 seconds before** the shortcut and **15 seconds after**. You can inspect processes that have already exited, compare snapshots and share a redacted replay.

The desktop app and command-line profiler are written in Rust. Monitoring runs locally under a standard Windows account.

## Getting started

Build on Windows x64 with [stable Rust](https://rustup.rs/), Git and a Windows linker. The GNU toolchain requires MinGW-w64 with `windres`. The desktop renderer requires an OpenGL-capable graphics driver.

```powershell
git clone https://github.com/zamin-naqvi/velltick.git
cd velltick
cargo build --release --locked --workspace
.\target\release\velltick.exe
```

The build produces two executables in `target\release`.

| Executable | Purpose |
| --- | --- |
| `velltick.exe` | Desktop monitor, incident recorder and process inspector |
| `pulse.exe` | Command-line workload profiler and report generator |

To explore a sample recording without compiling Rust, open [`playground/index.html`](playground/index.html) from the checkout in a browser. The viewer works offline and reads only the example data or a file you select.

## Incident recording

1. **Capture.** While Velltick is running, press `Ctrl + Shift + B` or select **Capture incident**. Recording continues for 15 seconds.
2. **Rewind.** Open **History**, select the incident and drag the timeline to a sample. Select a CPU peak to inspect the busiest process observed at that instant.
3. **Investigate.** Check the process history, foreground changes and start or exit events around the peak. Use **Return to live** to resume the current view.

The graph passes through the measured samples. Hover values, exports and diagnostics use the original readings. Gaps indicate missing measurements. A process that starts and exits between polls can go unobserved.

## Process inspection

![Velltick process table filtered by executable name, with CPU and memory history in the inspector](docs/inspector.png)

| Task | How to use Velltick |
| --- | --- |
| Find a process | Search by executable name or PID, or switch to the parent–child tree. |
| Compare processes | Ctrl-click rows to compare resource use. Shift-click column headers to add sort keys. |
| Investigate a file | Inspect its location, version metadata and offline Windows signature result. |
| Track a regression | Save a baseline in **What changed** and compare process counts, memory and CPU usage at a later sample. |
| Monitor a workload | Pin a process, configure a memory budget or keep selected metrics visible in the always-on-top mini monitor. |

Process actions check both the PID and the Windows creation time. Historical samples are read-only. Ending an eligible process requires confirmation.

## Workload profiling

`pulse run` starts a command in a Windows Job Object and accounts for its descendants, including short-lived child processes. Reports include elapsed time, CPU time, peak committed memory, I/O transfer counts and process count.

```powershell
$pulse = ".\target\release\pulse.exe"

& $pulse run --out baseline.json -- cargo build
# Repeat after the change, with the same build profile and cache state.
& $pulse run --out current.json -- cargo build
& $pulse compare baseline.json current.json > comparison.md
```

For CI, set one or more limits before the command separator.

```powershell
& $pulse run --max-ms 60000 --max-cpu-ms 240000 --max-mib 4096 -- cargo build
```

A successful run returns `0`. A failed command returns `1`, and a successful command that exceeds a budget returns `2`. Use workloads that terminate on their own. The profiler waits for all descendants to exit.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl + Shift + B` | Capture an incident globally while Velltick is running |
| `Ctrl + K` | Open the command palette |
| `Ctrl + F` | Find a process |
| `Ctrl + P` | Pause or resume the view while sampling continues |
| `Ctrl + M` | Toggle the mini monitor |
| `Ctrl + B` | Collapse or expand the sidebar |
| `Esc` | Dismiss the active dialog, inspector or filter |

## Data and privacy

The rolling process history stays in memory. Optional long-term history keeps one system reading per minute for up to seven days, without process names. Settings, saved baselines and local incident files use `%LOCALAPPDATA%\Velltick` by default.

Saved incidents and baselines can contain executable names and process IDs. **Export redacted replay** replaces process identities with numbered labels and converts timestamps to relative offsets. Review exports before sharing them. See [Security and privacy](SECURITY.md) for details.

## Development

| Component | Responsibility |
| --- | --- |
| [`crates/engine`](crates/engine) | Windows counters, background sampling, bounded history, diagnostics and replay redaction |
| [`crates/desktop`](crates/desktop) | Native egui interface, chart rendering, process table, tray and keyboard integration |
| [`crates/pulse`](crates/pulse) | Job Object accounting, budget checks and Markdown reports |
| [`playground`](playground) | Standalone replay viewer built with HTML, CSS and JavaScript |

```powershell
cargo fmt --all -- --check
cargo clippy --locked --release --workspace --all-targets -- -D warnings
cargo test --locked --release --workspace
```

See the [contribution guide](CONTRIBUTING.md), [benchmark methodology](docs/BENCHMARKS.md) and [changelog](CHANGELOG.md).

## License

Velltick is distributed under the [MIT License](LICENSE).
