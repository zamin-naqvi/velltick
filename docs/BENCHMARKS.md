# Measurement notes

A preliminary visible-window run used Windows 11 Pro build 26300, an Intel Core i7-1185G7 (4 physical, 8 logical processors), 31.7 GiB usable RAM, stable Rust 1.100.0 GNU x64 and an optimized build. Sampling was set to 1,000 ms with default rolling history, no incident in progress and the overview visible. This run preceded the last optional archive and metadata changes. Those features were inactive. It represents one machine and a warm session, not lifetime overhead.

| Measurement | Observed |
|---|---:|
| Warm samples | 39 over 43.51 seconds |
| Mean total-machine CPU share | 0.314% |
| Mean working set | 136.83 MiB |
| Peak sampled working set | 140.55 MiB |
| Mean private commit | 69.37 MiB |
| Process I/O read / written | 0 / 34,230 bytes |

The working set exceeds the 100 MB target. It includes shared mappings. Private commit is a different measure and cannot substitute for working set. Process I/O includes non-storage transfers. Energy usage and physical disk writes were not isolated. The observation window is too short to assess leaks. No comparative performance claim is made.

## Repeat

Build the release, close other Velltick windows and run `./scripts/benchmark.ps1` from PowerShell. Keep the main view visible and avoid interacting with it. The harness starts a self-closing app, takes process readings roughly once a second and discards the first six seconds. It records the OS, CPU, RAM, total CPU seconds and byte counters. CPU share equals change in CPU time divided by elapsed time and logical processors. Inspect `target/benchmark.csv` locally.

Repeat with the same display scale, graphics driver, power mode and foreground workload. For tool comparisons, match refresh rates, window sizes, chart visibility and process counts. Report cold start separately. An idle check should be repeated over hours before calling memory stable.

The release probe on this host saw 349–351 processes, 12 windowed applications and eight logical CPUs. A sandbox run saw a restricted subset and lacked GPU and disk counters. Results from that restricted run were excluded.
