# Resume checkpoint

## Current stage

Preparing release 0.0.1 on development/media-inspector. Last tested UI commit
9c0498c19633970c5ccf032f9934e144638b4c78. Cargo version, Open placement,
About panel and screenshots updated. Debug build and 16 tests passed.
Working files include install.sh, packaging/install.sh, tests/install.sh,
README.md and .development notes. Both staged scopes passed. Finish the
offline tag build and confirm the installed version before publishing.
The public tag and release are pending the maintainer's command.

The implementation includes Cargo.toml, Cargo.lock, build.rs, src/*.rs,
ui/*.slint, ui/misty-media.svg, tests/lifecycle.rs and packaging/.
README.md and docs/ contain the operating guide and actual rendered views.
The most recent implementation added src/vlc.rs and the Matroska order
gate in the media, view, controller and playback modules. No intended local
changes remain outside Git.

## Previous verification before the version change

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
