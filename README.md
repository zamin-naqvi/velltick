<img src="assets/mark.svg" width="60" alt="Velltick logo">

# Velltick

**Rewind the slowdown.** A native Rust performance recorder for Windows.

When your laptop recovers before you can open Task Manager, press **Ctrl + Shift + B**. Velltick keeps up to the preceding 60 seconds and records another 15. In History, select the incident and click a CPU peak to inspect the busiest sampled process, even after it exits.

![CPU utilization and logical processors in the native Windows build](docs/performance.png)

**0.1.0 preview** · Windows x64 · MIT · [Verification and open work](docs/STATUS.md) · [Measurements](docs/BENCHMARKS.md)

The local build includes a 15-second capture at `dist/Velltick-demo.mp4`. The recording stays on the build machine. [Reproduce it locally](#record-a-demo). For a hands-on example, open [playground/index.html](playground/index.html) from a downloaded checkout. The example data is labeled. The browser cannot inspect Windows processes.

## Install or build

For a local package, run the unsigned per-user installer in `dist`, or extract the portable ZIP and open `Velltick/velltick.exe`. No system Task Manager replacement, service, administrator account or driver is required. There is no published package-manager installation command.

For source builds, use Windows, stable Rust and a functioning Windows linker. The tested GNU toolchain needs MinGW-w64 with windres. The desktop renderer uses OpenGL. From the repository root run

```powershell
cargo build --locked --release
.\target\release\velltick.exe
```

Run `./scripts/package.ps1` with Inno Setup 6 installed for the installer, portable ZIP and SHA-256 file. Run `./scripts/manifests.ps1 -ReleaseBase <HTTPS-release-directory>` only once a distribution location exists. These templates are unsubmitted. Check each local download against a trusted copy of its checksum.

## Investigate

1. **Start with the graph.** Switch metrics, expand the graph and select a time. Earlier and Later move the detailed chart when enough data has accumulated. Return to live to resume the view.
2. **Find a process.** Filter by executable name or PID, Shift-click headers to sort by multiple columns, Ctrl-click rows to compare and right-click to pin or copy. Tools that can modify a running app are disabled for historical samples.
3. **Capture the evidence.** Open History after capture completes. Compare the readings before, around and after the trigger. A CPU peak links to an observed contributor. Correlation cannot prove what caused a slowdown.
4. **Compare two moments.** Save a local baseline under What changed. Come back after a workload or rewind to another sample. Added and removed executable names, counts, RAM deltas and CPU percentage points are grouped by name.
5. **Share selectively.** Export a redacted replay and open it in the offline viewer. Names become numbered processes and timestamps become relative. Review the recording before sending it.

![Process inspector in the real app, filtered to Velltick](docs/inspector.png)

## Developer workloads

The companion CLI measures a launched Windows job and its descendants. Run the same workload twice under comparable conditions. In PowerShell use

```powershell
.\target\release\pulse.exe run --out baseline.json -- cargo build
.\target\release\pulse.exe run --out current.json --max-ms 60000 --max-mib 4096 -- cargo build
.\target\release\pulse.exe compare baseline.json current.json > comparison.md
.\target\release\pulse.exe report --input current.json --format markdown
```

Each report contains elapsed time, accumulated CPU time, peak committed bytes, process count, I/O transfer totals and a rough estimate of other CPU work. I/O is broader than disk traffic. Use `--max-cpu-ms` for a CPU budget. A workload failure returns 1 and a budget failure returns 2. Jobs wait for all descendants, so use terminating commands. Warm caches affect repeat builds. A command fingerprint warns about differing commands or directories without saving raw argument lists. It is not a secret-protection mechanism.

## Keyboard

| Shortcut | Action |
|---|---|
| Ctrl + Shift + B | Global incident capture while running, configurable in Settings |
| Ctrl + K | Search commands, then arrows and Enter |
| Ctrl + F | Find process |
| Ctrl + P | Pause or resume the view |
| Ctrl + M | Toggle always-on-top mini monitor |
| Ctrl + B | Collapse or expand navigation |
| Escape | Dismiss a dialog, inspector or filter |

## Architecture

- `crates/engine` samples sysinfo and native Windows counters on a worker thread. Timestamped samples, bounded history, deterministic findings, deltas and redaction live here.
- `crates/desktop` owns egui rendering, virtual rows, palette, tray, native file information, local settings and Windows integration.
- `crates/pulse` assigns a suspended workload to a Windows Job Object before it starts, then queries job accounting.
- `playground` is independent HTML, CSS and JavaScript. It reads replay files locally with no build step.

Windows Task Manager is built into Windows. Process Explorer supports lower-level handle and DLL searches. Velltick concentrates on before-and-after inspection, exited processes and redacted replay. See [reference notes](docs/REFERENCES.md) for the original sources and framework choice.

## Privacy and limitations

No accounts, telemetry, uploads or cloud services. Rolling samples live in memory. Saved baselines and optional incident persistence contain names and PIDs. The optional fixed-size archive stores seven days of minute-resolution system readings without names. Local data goes in `%LOCALAPPDATA%\Velltick` by default. Use Settings to clear history. Delete exported files separately. See [security notes](SECURITY.md).

**Why are some values unavailable?** GPU and disk counters depend on driver and Windows support. The first sample lacks some rate measurements. Process CPU is normalized by logical processor count. Per-process I/O can include non-disk transfers.

**Can a process disappear between samples?** Yes. This is polling. Events shorter than the interval may be missed. History begins when Velltick starts.

**Is it lightweight?** One warm run measured 0.31% CPU and a 136.8 MiB working set. The working set exceeded the project target. [Method and caveats](docs/BENCHMARKS.md).

## Record a demo

With FFmpeg and Python installed, use a new local capture folder. The demo mode hides the names of other applications and drives the actual native views. The final edit holds the selected historical frame, overlays the real compact view, then adds the logo. Review all output before sharing.

```powershell
$env:VELLTICK_HOME = Join-Path $PWD 'target/check-demo'
Start-Process -FilePath '.\target\release\velltick.exe' -ArgumentList '--demo' -Wait
New-Item -ItemType Directory -Force dist
python scripts/demo.py target/check-demo --hold-history
```

[Contribute](CONTRIBUTING.md) · [Roadmap](docs/STATUS.md) · [Change log](CHANGELOG.md) · [MIT license](LICENSE)
