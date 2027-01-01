# Resume checkpoint

## Current stage

Header and About dialog complete for 0.0.1, based on 86fd006. Cargo files, controller, view, Slint UI, README and snapshots updated. Offline debug build and 16 tests passed, six external checks skipped. Next verify the system installer in staging. No release published.

Previous build 0.1.0 is ready for a GNOME workstation test on branch
`development/media-inspector`. Last tested implementation commit
`089a51a37dde1d1da48886f561c9efa06e54996d`. The follow-up commit changes
only .development/PROGRESS.md, .development/FINDINGS.md and this file.
Use `git log -1 --oneline` for the latest documentation revision.

The implementation includes Cargo.toml, Cargo.lock, build.rs, src/*.rs,
ui/*.slint, ui/misty-media.svg, tests/lifecycle.rs and packaging/.
README.md and docs/ contain the operating guide and actual rendered views.
The most recent implementation added src/vlc.rs and the Matroska order
gate in the media, view, controller and playback modules. No intended local
changes remain outside Git.

## Verified

- Rust 1.101.0, Slint 1.19.1, Linux x86_64 on a separate build host.
- cargo fmt --check and cargo clippy --locked --all-targets -- -D warnings.
- cargo build --locked and cargo build --release --locked.
- cargo test --locked passed 16 tests with 6 external tests skipped.
- cargo test --locked -- --include-ignored passed all 22 tests.
- 60 parallel fixture-suite rounds after the lock fix, all 300 checks passed.
- MPV 0.40 and VLC 3.0.24 used dummy outputs. HDR scripts were test fixtures.
- Staged release install, desktop-file-validate, CLI help and version,
  unchanged pre-existing mimeapps.list and isolated GIO Trash succeeded.

## Next steps

1. Check out the branch. Read README.md and the other .development files.
   Check `git status -sb` and preserve any workstation changes.
2. Run `cargo run --locked --release` on the target GNOME Wayland desktop.
   Test the native picker, dragging a local file, clipboard, system icons
   and file manager Open With. The installer does not set MIME defaults.
3. Test a real SDR video and a known HDR video with MPV. Configure the
   existing executable paths in HDR settings. Check manual Enable and
   Disable, then automatic playback, Stop, player close and application
   close. Confirm the display state independently of script exit status.
4. Check Clapper launch and window handoff on the target desktop. Its
   embedded track selection and automatic HDR are disabled. Verify live
   video, audio, hardware decoding and desktop scaling on the workstation.
5. Record new findings and commit the next milestone. Keep personal paths,
   test media and script contents out of the repository.

## Known limits

Offscreen renders cannot verify the compositor or hardware. VLC track
selection is gated on two probes agreeing on Matroska order. Backgrounding
scripts cannot provide a reliable playback lifetime. A forced kill or
power loss can leave a pending HDR marker. Check the display and use the
manual Disable action when safe. No physical HDR scripts ran here.
