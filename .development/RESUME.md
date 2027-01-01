# Resume checkpoint

## Version 0.0.2

Based on c17626f. Cargo files, install.sh, README, ui/main.slint and docs updated. Release build, formatting, 38 tests and staged system reinstall passed. Next publish the release at this commit and reinstall on the desktop. GitHub release authentication and workstation access are unavailable here.


## Current stage

The implementation in TRACK_SELECTION.md is complete on the development
branch. The last tested code commit is c3658cec26df0a372128497a4a7193ead8b5a715.
Only documentation and verification notes follow it. Read this checkpoint
before using older release notes. The GitHub tag installer does not select
this branch. No tags or MIME defaults were changed.

The workspace copy was reconstructed from GitHub with checked blob hashes.
Use the remote commit IDs below. The local mirror has different commit IDs.
Each published tree matched the local Git tree before a fast-forward update.

- 9f953eb fixed MPV verification, identity checks, HDR error propagation,
  config preservation and ambiguous indices. Changes are in src/{config,
  media,mpv,controller,playback,hdr}.rs, ui/main.slint and tests/lifecycle.rs.
- 08323ed added typed config, selection.rs, media evidence and tests/tracks.rs.
- 3d241ad added src/preferences.rs, src/{main,controller,view}.rs,
  ui/main.slint, README and docs screenshots.
- c3658ec added keyboard focus, concurrent background config edits and
  MPV integration with saved preferences.

## Current verification

The clean baseline passed 22 tests on the build host. Regressions reproduced
before repairs included invalid stream indices, unverified MPV ID responses,
lost extension keys, failed HDR cleanup reporting, keyboard focus and UI writes.

- Rust 1.101.0 and Slint 1.19.1 on Linux x86_64. Debug and release built with
  Cargo.lock. Formatting and all-target Clippy with warnings denied passed.
- The standard test run passed 32 tests with six opt-in checks skipped.
  The extended run passed all 38 tests, including all six external checks.
- Real MPV 0.40 used null outputs. VLC 3.0.24 used dummy outputs. FFmpeg,
  ffprobe, MediaInfo, ExifTool and isolated GIO Trash were exercised.
  HDR enable and disable used disposable fixture scripts only.
- Offscreen Slint renders covered 960x620, 1250x824 and 1880x980.
  Space, Tab and language input were dispatched in the subtitle dialog.
  The renderer also received a 1.5 scale factor change.
- sh tests/install.sh passed. Both release installation modes were staged
  with DESTDIR and matched the original release binary. The desktop entry
  passed desktop-file-validate. Version and help output worked.

## Next steps

1. On the target workstation check git status and preserve local edits.
   Fetch development/media-inspector, fast-forward only, and run
   cargo run --release --locked from that branch. Check the current version with --version.
2. Verify the native picker, drop, icons, scrolling and clipboard on GNOME
   Wayland. Check real display scaling, keyboard traversal and Clapper handoff.
3. Enable Audio and Subtitle preferences for MPV. Test rus and Full with the
   original MKV, then Forced, Off and a manual row. Check selected tracks in
   the player. The original file was not available to the build host.
4. With trusted executable paths, test real SDR and HDR output, stop, EOF and
   close. Independently confirm display state. Do not run unverified commands.
5. Write down workstation findings before the next commit.

## Known limits

Offscreen renders cannot verify the compositor or hardware. VLC track
selection is gated on two probes agreeing on Matroska order. Backgrounding
scripts cannot provide a reliable playback lifetime. A forced kill or
power loss can leave a pending HDR marker. Check the display and use the
manual Disable action when safe. No physical HDR scripts ran here.
