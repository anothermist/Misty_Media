# Resume checkpoint

## Current stage

Both dialogs and selection previews implemented. Begin keyboard, concurrency and end-to-end review.

Last synchronized commit 08323edfc0b4ecc5f285b7e5acb64715480cdeaf. See git log -1 for the latest checkpoint.

Files: src/controller.rs, src/view.rs, src/preferences.rs, src/main.rs, ui/main.slint, README.md, docs.

Checks: Debug build and all three controller and render tests passed. Captured 960x620, 1250x824 and 1880x980 with 22 tracks. Simulated 150% scale passed.

Next: Exercise Tab navigation and async settings writes. Verify release, strict Clippy, combined tests and staged install. No live GNOME session or hardware HDR.

## Previous release stage

Release candidate 0.0.1 on development/media-inspector. Last successful
implementation commit 4c13925191730223f6cd7288f1d9fbce6253e527.
Only checkpoint notes follow. No pending code edits. The UI and Cargo
changes are in 9c0498c19633970c5ccf032f9934e144638b4c78. The installer
commit changes install.sh, packaging/install.sh, tests/install.sh, README
and development notes.

Formatting, strict all-target Clippy, debug build, 16 tests and both staged
install modes passed. Six external tests were skipped. The release build
from a temporary local tag installed under DESTDIR and reported 0.0.1.
Desktop validation passed. No system files or public tags were changed.

Next, the maintainer can publish from the verified commit with
`gh release create v0.0.1 --repo anothermist/Misty_Media --target 4c13925191730223f6cd7288f1d9fbce6253e527 --title "Misty Media 0.0.1" --notes "Initial Linux release with media inspection, configurable launchers and HDR script support."`
Then follow the tagged installation section in README and verify GNOME
integration below. The public download remains untested until publication.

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
