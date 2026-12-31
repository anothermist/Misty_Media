# Engineering Decisions

- Native Rust and Slint application.
- No Electron.
- No localization.
- Reuse Misty_Bridge styling where compatible.
- Player-specific adapters.
- Asynchronous process supervision.
- Never fabricate unsupported playback telemetry.
- Disable unsupported track selection controls.
- Prevent duplicate HDR switching.
- Do not modify MIME defaults without approval.
- Do not automatically delete media files.
- Keep personal configuration outside the repository.

Use the same Slint release and geometry as Bridge with a small independent
theme. No dependency on the sibling checkout. Use a bounded message channel
to bring worker results to the UI. Keep original paths in Rust.

Use MediaInfo as enrichment and fallback. A missing FFmpeg stream index
disables selection. PQ indicates HDR but does not prove HDR10. An untagged
10-bit source stays Unknown. Desktop entries use gio launch and custom
executables receive one absolute filename argument without a shell.
