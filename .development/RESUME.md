# Resume checkpoint

## Misty Media 0.0.3 verified on the build host

Latest published implementation commit
`d7c67c8c50755d0d690d2033419f3df1558a4c49`. The tree hash matches GitHub.
README now pins this implementation for system reinstallation.

Branch `development/media-inspector` started at the published v0.0.2 commit
ca76bf7a5f3acee617ddd233584516a91d23c03d. This build workspace uses a
reconstructed mirror with verified blob and tree hashes. Use the GitHub
commit IDs for checkout. The local mirror has a different parent history.

- Changed Cargo.toml and Cargo.lock, LICENSE, README, both installers,
  desktop metadata and PNG fallback, src/{controller,main,preferences,
  selection,view}.rs, ui/main.slint, tests/{install.sh,desktop_icon.py,
  tracks.rs}, docs screenshots and .development notes.
- Baseline passed 32 tests with 6 optional checks skipped. The first
  0.0.3 run passed 35 standard and 41 extended tests. Debug build, format,
  staging and GTK icon discovery passed. A private Wayland connection
  recorded the ID actually sent by the app. Test-only HDR scripts ran.
- Language and title hints are examples. Audio language aliases normalize
  to jpn then eng. No settings migration is needed. The new license offer
  names all earlier revisions while respecting rights previously granted.
- The final source passed all 41 extended tests, formatting and all-target
  Clippy with warnings denied. Verified 960x620, 1250x824 and 1880x980
  offscreen layouts. The three updated README shots match the test output.
- Rust 1.101.0 and Slint 1.19.1 on Linux x86_64. Both optimized binaries
  built with Cargo.lock. Upgraded 0.0.2 to 0.0.3 and reinstalled 0.0.3 in
  both a staged /usr/local prefix and an isolated XDG home. Settings and
  MIME defaults matched the originals byte for byte. Verified --license,
  --version, desktop-file-validate, GIO, GTK 3 and the release Wayland ID.
- Bootstrap tests used a local Git fixture and prebuilt binaries. Both a
  tag and an older pinned commit resolved despite a newer branch tip.
  GitHub readback verified the published script and implementation tree.
  A live install from raw.githubusercontent.com was not run.
- The remaining files in this checkpoint are README.md and the progress,
  findings and resume notes. The application source is unchanged.
- No existing tags or MIME defaults changed. The installer supports a full
  commit as the second argument for reproducible installation before tagging.

## Workstation checks

1. Run the pinned README reinstall command on the workstation. Confirm
   Misty Media 0.0.3. On GNOME Wayland, launch from the application grid
   and verify the same icon in the dash and switcher. Check the native
   picker, drag and drop, clipboard, display scaling and Clapper handoff.
2. Open a real MKV, check automatic Japanese then English audio, Full or
   Forced subtitles and an explicit override with MPV. A player can make
   its own choice when the subtitle fallback is Player default.
3. Test SDR and HDR with trusted executable paths. Confirm Stop, EOF and
   close restore the physical display. A forced kill or power loss may
   leave a marker. Check playback and use manual Disable when safe.
4. Keep current branch edits safe and preserve historical tags. Follow
   README for build prerequisites, installation and verification.

## Limits

This host has no live GNOME session, original media, user scripts or HDR
hardware. The Wayland test verifies the transmitted ID only. VLC control
requires two probes agreeing on Matroska order. Detached players cannot
prove the end of playback. See FINDINGS.md and DECISIONS.md for context.
