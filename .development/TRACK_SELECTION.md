# Engineering task for the next high-reasoning session

Work directly on anothermist/Misty_Media, branch development/media-inspector.
Read all .development files, README, the entire Rust and Slint source,
tests and packaging. Inspect Misty_Bridge before changing visual tokens.
Report actual Git status and preserve workstation edits. Start with a baseline
build and tests. Implement and verify fixes, do not stop at an audit.
Keep English throughout the project. Update RESUME before and after each
stage with commit, paths, findings, checks, outstanding risks and next steps.
Commit each stable milestone. Do not publish tags or change MIME defaults.

## 1. Review and repair

Trace file manager, CLI and drop through probe, normalization, rendering,
launch, IPC, stop, cleanup and Trash. Rank concrete defects by impact.
Add regressions before fixing failures. Review malformed or conflicting
metadata, unbounded output, UI blocking, stale asynchronous results, config
migration, argument boundaries, symlinks, file replacement, concurrency and
shutdown. Check that an HDR lease is released once after enable on every
exit path, including failed spawn. Test with fixture scripts only. Distinguish
HDR metadata from display state. Keep executable path validation. Never
evaluate pasted commands through a shell. Verify the console receives
output while hidden and remains usable during playback.

## 2. Implement both track settings panels

Wire the disabled Audio and Subtitles gears to accessible independent
dialogs with Save, Cancel and Reset. Use the existing Misty style. Keep
the two lists independently scrollable and the players at the bottom.
Persist typed preferences in the existing XDG TOML with backward-compatible
serde defaults and atomic writes. Preserve unrelated keys and HDR settings.

- Audio: ordered preferred languages, optional preferred title or dub studio,
  commentary and audio-description exclusions, default-track fallback.
- Subtitles: ordered preferred languages, Full or Forced selector with Full
  initially selected, SDH preference, and explicit missing-match behavior
  (player default or Off). Never silently substitute Forced for Full.
- Keep legacy player defaults until a preference is saved. Manual selection
  or Off overrides automatic choices for the current file. Auto re-evaluates
  preferences. Reset transient choices on file change. Recompute after
  settings changes and launcher changes without rewriting preferences.
- Show resolved track and a short reason. Unsupported launchers must never
  imply that selection will be honored. Preserve manual controls.

## 3. Resolve tracks predictably

Use a pure tested resolver. Normalize ISO language aliases, region suffixes
and missing tags. Preserve raw metadata and provenance. Forced disposition
is positive evidence. Also recognize explicit title tokens such as forced,
full, signs only and language-specific equivalents in file metadata.
Default is independent from Forced. An unset forced bit alone does not prove
Full. Treat ambiguous evidence conservatively and document conflicts.
Keep SDH independent. Rank by ordered language, eligible type and explicit
preferences, then default flag and stable stream order. Never confuse a
display row, ffprobe index, MediaInfo ID and player ID.

Acceptance fixture: three audio tracks (rus MovieDalen default, ukr
Postmodern, eng original) and seven subtitles including rus #1 named
forced with only Default set and rus #2 named full. With rus preferred,
Full must choose #2, Forced must choose #1, and Off must disable subtitles.
Test missing, duplicate, conflicting and untagged tracks, SDH, Unicode,
commentary, sparse indices, no matching language and audio-only files.

## 4. Verify end to end

Confirm MPV IPC selected IDs before unpausing. Verify VLC only for proven
layouts. Keep Clapper controls disabled until tested support exists.
Test Stop, player exit, failed launch, HDR cleanup and safe Trash. Capture
offscreen snapshots at 960x620, 1250x824 and 1880x980 with many tracks,
long names, console and dialogs. Verify keyboard navigation and scaling.
Run cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings,
cargo test --locked, available ignored integrations, cargo build --release
--locked and sh tests/install.sh after a debug build. Update README and
checkpoints. Report commit IDs, tests actually run and unverified GNOME,
hardware or player behavior separately.
