# Misty_Media Development Plan

## Technology
- Rust + Slint.
- Linux, GNOME, Wayland.
- English-only UI, scripts, logs and documentation.
- Misty Media Source License 1.0 for original work in 0.0.3. Respect prior GPL grants.
- Reuse the Misty_Bridge visual design.

## Features
- Media inspection using MediaInfo and ffprobe.
- Video, audio and image support.
- Prominent resolution and HDR indicators.
- Detailed, readable metadata tables.
- Configurable application launchers with native icons.
- Default video launcher order: MPV, Clapper, VLC.
- Settings gear beside each launcher.
- Installed application discovery.
- Custom launcher script configuration.
- Audio and subtitle track selection where supported.
- Image viewer selection.
- Live playback console with stdout and stderr.
- MPV IPC playback telemetry.
- Configurable HDR enable and disable scripts.
- Manual Run buttons for both HDR scripts.
- Automatic HDR lifecycle management.
- Safe cleanup after playback interruption or failure.
- Stop, Clear, Copy and Delete controls.
- Confirmed deletion through system Trash.
- Desktop and MIME integration.
- Drag and drop.
- Persistent XDG configuration.

## Development stages
1. Inspect Misty_Bridge architecture and reusable styles.
2. Initialize Rust and Slint application.
3. Implement metadata inspection and normalization.
4. Build the main interface.
5. Implement application discovery and launchers.
6. Implement playback lifecycle and console.
7. Implement HDR automation.
8. Implement track selection.
9. Implement image and audio support.
10. Implement desktop integration.
11. Test, optimize and document.

## Persistence
Maintain PLAN.md, PROGRESS.md, FINDINGS.md,
DECISIONS.md and RESUME.md throughout development.

Save findings immediately.
Update checkpoints before and after major changes.
Commit each stable milestone.
Keep the project resumable after session limits.
Do not repeat completed research.

## Acceptance checks

- Test mixed streams, image preview, unknown metadata, Unicode paths and
  corrupt settings. Inspect before launching. Never change MIME defaults.
- Exercise real MPV with null outputs, manual stop and natural end.
- Simulate HDR success, spawn failure, cancellation, contention and recovery.
- Verify Delete only offers confirmed Trash for the interrupted original.
- Check UI at multiple sizes, build, format, test and lint. Separate host
  validation from checks still needed on a GNOME Wayland workstation.

## Release 0.0.1
Verify staged user and system installations, confirm the tagged build and record the exact publication procedure.

## Track selection revision
Complete the compact inspector and console split, then follow TRACK_SELECTION.md for automatic selection and full engineering review.

## Completion
Implementation and build-host acceptance are recorded in RESUME.md. The remaining checks require the workstation display and media.
