# Delivery checklist · 0.1.0 preview

## Implemented and exercised

- [x] Stable Rust workspace, embedded Windows icon, release executable and CLI.
- [x] Windows 11 x64 sampling of processes, CPU, memory, GPU counters, disk, network, battery and foreground PID. Read-only service and startup inventory views.
- [x] Native screen capture test of 15 pages, including the inspector, light and dark modes. A live short capture finished with 36 samples. Tray icon registration succeeded.
- [x] Rolling retention, gaps, duration, PID reuse, comparison, numeric archive serialization, redaction, receipts and sustained pressure tests.
- [x] Offline viewer opened a 41-sample Rust export in Edge. Search, inspector, chart selection, theme and invalid data rejection exercised.
- [x] CLI child accounting on Windows, Markdown comparison, budget failure exit code 2. Disposable shortcut relocation and restore test without touching real startup items.
- [x] Format check, strict release Clippy and 19 release tests. Matching hashes for clean per-user install, uninstall and portable packaging.
- [x] Window render buffers at 1280 × 720, 1366 × 768, 1920 × 1080, 2560 × 1440 and 3840 × 2160. Last two used 150% and 200% application scaling. These do not represent separate physical monitors.
- [x] Real local 15-second product capture with other application names concealed. Reviewed product stills included. The recording stays outside Git.

## Implemented with limited verification

- [ ] Validate the global hotkey, tray menus and hidden-window recovery across Explorer restarts. Registration and sampling have been exercised. Shortcut conflicts report an error.
- [ ] Exercise native termination and priority changes on disposable windowed targets. Refusal tests cover self, invalid creation time and protected PIDs. No live user application was ended.
- [ ] Test file properties, full settings round trips between interactive sessions, reduced motion, screen readers, fast switching, alert cooldowns and hand-operated keyboard navigation.
- [ ] Long-duration archive, RAM growth, battery drain and overhead comparisons with other monitors. The fixed archive retains minute samples. Old slots are ignored after a week and overwritten on reuse. Delete history to remove the file.
- [ ] Windows 10, ARM64, multiple monitors, hybrid graphics and machines without a usable OpenGL driver remain unverified. No ARM64 binary is distributed.

## Open roadmap

- [ ] Event-based recording of sub-interval tasks, richer foreground and responsiveness timelines, per-process network accounting and energy estimates.
- [ ] Individual GPU and engine breakdowns, temperatures, throttling, kernel time, paging rates, physical disk health, detailed battery wear and frame-time/FPS capture. Mini monitor supplies system readings only.
- [ ] Publisher search, additional process columns, drag reordering, affinity and efficiency controls, more precise developer project attribution and synchronized multi-process charts.
- [ ] Long-term per-process storage, exclusions, multi-period comparisons, startup inventory differences, daily receipts, causal diagnostics and installation tracking. Baselines compare executable groups at two points.
- [ ] Extended startup management. Run key entries remain read-only. Only eligible personal Startup folder shortcuts support moving and undo. No security service or machine-wide configuration changes.
- [ ] More alert types, theme editing, declarative community dashboard schema, localization, additional shared transitions and full accessibility validation.
- [ ] Code signing, hosted demo, package-manager validation and submission, release publishing and external launch. The source repository is private. No release or post has been published.
