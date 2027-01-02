# Progress

- [x] GitHub repository created.
- [x] GPL-3.0 license initialized.
- [x] Repository cloned.
- [x] Development environment inspected.
- [x] Reference UI files located.
- [x] Persistent development documentation initialized.
- [x] Application implementation.
- [x] Inspected Bridge and selected UI metrics.
- [x] Cargo setup, metadata and config models, initial application discovery.
- [x] Slint interface and runtime integration.
- [x] Initial six library tests passed. Slint build passed after removing
  circular size bindings. Added a software-rendered layout test.
- [x] Slint offscreen rendering at 1250x824 and 960x620, three dialogs.
- [x] MPV IPC, foreground supervision, HDR lock, cleanup, safe Trash primitive.
- [x] Five lifecycle tests including actual MPV 0.40 with null outputs.
- [x] UI event loop, file picker, winit drops, script and launcher callbacks.
- [x] Desktop integration validated in a temporary home. Debug build passed.
- [x] Recovered the d8157a4 tree from GitHub and verified all 30 file hashes.
- [x] Repeated the five parallel lifecycle tests 60 times after explicit
  advisory unlock. All 300 checks passed.
- [x] All 20 extended checks passed. Includes MPV playback and stop, image
  preview, JPEG EXIF, FLAC, malformed input and isolated GIO Trash.
- [x] Formatting and Clippy with warnings denied passed.
- [x] Usage guide and actual offscreen Slint renders included.
- [x] VLC 3 Matroska adapter with order validation and real decoder tests.
- [x] All 22 extended tests passed after adding VLC support.
- [x] Release binary built, installed in a temporary home and verified
  against the build output. A pre-existing mimeapps.list was unchanged.
- [x] Final debug and release builds, 16 standard tests and all 22 extended
  tests, formatting, strict Clippy and staging completed for 089a51a.
- [ ] Verify target GNOME shell, display switching and Clapper window handoff.
Updated header, About dialog and Cargo version to 0.0.1. Verified snapshots at 960 and 1250 pixels.

Added the v0.0.1 GitHub installer and system-wide installation option. Staged tests cover both scopes, Exec paths, icons, invalid flags, missing binaries and existing MIME defaults.

The local v0.0.1 tag fixture built in release mode via install.sh and passed staged desktop validation and the installed version check. Verified build inputs match 4c13925. Public release pending.

Console now occupies a separate page. Independent track lists, equal header buttons, explicit HDR caption, script guidance and bottom launchers passed offscreen rendering.

- [x] MPV aid and sid readback before unpause, unique stream indices, extension-safe TOML overlay, symlink playback identity checks, cleanup failure reporting. All 27 extended tests passed.

- [x] Typed audio and subtitle preferences, alias normalization, SDH ranking, title and disposition evidence, language priority and conservative fallback. Seven dedicated resolver tests passed.

- [x] UI, setting drafts, player fallback, manual overrides, reasons, 22-track renders at three sizes and a simulated scale change.

- [x] Keyboard draft editing, serialized background writes, concurrent edits and generated MKV with automatic MPV selection.

- [x] Final verification at c3658ec. Standard suite 32 passed, 6 skipped. Extended suite 38 passed. Debug, release, formatting, strict Clippy and staged installation passed. No hardware or compositor claims.
Version 0.0.2 moves Console before About. Release build and staged reinstall passed.

## 0.0.3
- [x] Verified the ca76bf7 source tree and read the release and track notes.
- [x] Added field examples, version metadata, license text and attribution.
- [x] Bound launcher and window IDs. Checked the debug binary's Wayland request and staged and isolated user installs.
- [x] First extended run passed all 41 tests. Reviewed the updated preference and About snapshots.
- [x] Implementation d7c67c8 is on GitHub. Verified the tree and read back the remote manifest, desktop entry, installer and license.
- [x] Repeated all 41 extended tests after the final wording update, checked the three screenshots and ran strict Clippy.
- [x] Built optimized 0.0.2 and 0.0.3. Upgraded and reinstalled in an isolated home and staged system prefix. MIME defaults and settings were byte-identical. Verified the release app ID and icons.
- [x] Adopt Misty Public License 1.0.
