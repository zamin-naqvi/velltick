# Contributing

Build on Windows with stable Rust. Read [the current scope](docs/STATUS.md) and [architecture notes](docs/REFERENCES.md). Keep pull requests small enough to review. Include the Windows build, compiler target, test commands and any known limitations. Use disposable test processes. Never attach unreviewed real process lists, raw snapshots or session recordings.

Run these checks before opening a pull request.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --release --workspace --all-targets -- -D warnings
cargo test --release --locked --workspace
cargo build --release --locked
```

## Data and design contributions

- **Process explanations** belong in `assets/processes.json`. Use a lowercase exact executable filename and one plain-language string about purpose, typical load and effects of closing it. Include authoritative evidence in the PR. A filename is never a trust decision.
- **Layouts** are metric orderings in `workspace.rs` with matching labels in `tools.rs`. Keep label and value indexes in sync. Exported settings are data only. Include a test for any new input validation.
- **Themes and charts** use `design.rs`. Include an actual capture in both themes, reduced motion enabled and a 1280 × 720 check. Avoid unexplained colors and synthetic values in the native app.
- **Localization** proposals should include keyboard access, longer text and plural examples. The first build ships in English.
- **Performance** changes should include the same hardware, sampling interval, OS build, measurement duration and units before and after. State whether memory is private commit or working set.

For Win32 code, document pointer validity, ownership and failure paths. Keep OS access out of analysis code. Add tests for gaps, unknown values, inaccessible processes and PID reuse. Submit original material or identify a compatible license.
