# Design and engineering notes

The references below informed the workflows. No upstream application code, branding, fonts or icon files were imported. Velltick draws an original three-stroke mark and reads Segoe UI, Windows system glyphs and Consolas from the local OS.

| Reference | Observation and decision |
|---|---|
| [Argus](https://github.com/Ray-lea/Argus), [service architecture](https://github.com/Ray-lea/Argus/blob/main/docs-en/architecture/task-manager.md), [classification report](https://github.com/Ray-lea/Argus/issues/550) | Rust and GPUI can support a sophisticated desktop monitor. The reported ambiguity of service grouping favors an explicit separate Services inventory. Velltick leaves the system Task Manager shortcut and registry interception alone. |
| [Process Explorer](https://learn.microsoft.com/en-us/sysinternals/downloads/process-explorer) | Pair a sortable process list with contextual details. Use the detail pane for sampled history. Handle and DLL searches remain reasons to use Process Explorer. |
| [System Informer discussion 2537](https://github.com/winsiderss/systeminformer/discussions/2537) | A user wanted CPU attribution across an interval. Retain exited process rows, peak timestamps and links to sampled process details. |
| [Windows Task Manager](https://learn.microsoft.com/en-us/shows/inside/task-manager/) | Keep resource and process navigation familiar. Do not assume percentages agree across tools. CPU time, utility and sampling intervals differ. |
| [Activity Monitor](https://support.apple.com/en-lamr/guide/activity-monitor/-actmntr1001/mac) | Keep background processes visible, with drill-down from a single row. |
| [Stats issue 2449](https://github.com/exelban/stats/issues/2449) | A report of trouble during high CPU usage motivates separating sampling from rendering. This is an individual report, not a measured comparison. |
| [Mission Center](https://missioncenter.io/) and [Resources](https://github.com/nokyan/resources) | Use device views alongside application summaries. Keep an explicit distinction between application windows and grouped executable names. |
| [Linear](https://linear.app/docs/editor) and [Raycast](https://manual.raycast.com/action-panel) | Make commands discoverable through a searchable keyboard panel and keep actions near selections. |

## Windows build

The inspected host had stable Rust for x86_64-pc-windows-gnu and windres. It lacked the MSVC and SDK environment in the [GPUI Windows instructions](https://github.com/zed-industries/gpui/blob/main/docs/src/platforms/windows.md). The native fallback uses eframe 0.32.3, egui custom painting, AccessKit, winit and OpenGL. It needs a working OpenGL driver. No WebView or embedded browser is involved. This was an environment decision. There was no head-to-head renderer benchmark.

The inspector checks the file on disk using [WinVerifyTrust with cache-only retrieval](https://learn.microsoft.com/windows/win32/api/wintrust/ns-wintrust-wintrust_data). Version resources are self-reported. A negative or missing verification result may reflect an offline machine or catalog-only signing. A successful check does not guarantee safety.

The exact-name search for Velltick found no obvious monitoring software collision. It was not a trademark clearance.
