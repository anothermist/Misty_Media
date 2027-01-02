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

MPV uses a per-child socket pair and observes its own session. Resolve
selected tracks while paused. Use one automatic HDR session per config
directory with a nonblocking file lock and a persistent pending marker.
Manual Disable under the same lock clears an abandoned marker. Never
execute a recovered command automatically at startup. Desktop handoffs
cannot establish ownership of playback, so automatic HDR refuses them.

Use VLC type-specific ordinals for Matroska streams only when the two
probes agree. Reject selections with missing stream indices. Keep the
Clapper adapter on its own player defaults. Its application instance may
outlive the launcher process and cannot reliably own automatic HDR.

## Release 0.0.1
Build from the version tag without privilege. Use sudo only for final system file installation and desktop cache updates. Preserve the existing per-user checkout installer.

Keep the two settings gears disabled until preferences can be saved and honored. Preserve the distinction between the Default and Forced flags.

Normalize language codes only for comparison. Keep raw language and title in the model. Reject conflicting subtitle evidence. Prefer an explicit Off fallback over substituting a forced track for a full one. Opt in separately for each type.

## Version 0.0.3

Use separate language and title examples in empty fields. Keep saved values,
manual choices, automatic selection and conservative subtitle defaults intact.
The GNOME launcher, StartupWMClass, window and hicolor icons share one ID.
Use the existing SVG plus a 256px PNG fallback. Install the license with
both scopes and embed it for offline access via --license.

The maintainer requests No Anthropic, No Claude for all revisions.
Use a separate license for original work the licensor controls. Offer it
as an additional option for earlier revisions. Prior GPL rights remain
available. Preserve the old tags. Use Slint's royalty-free desktop option
with AboutSlint in the top-level About dialog.

Keep tag installation as the default. Accept an explicit full GitHub commit
for reproducible installs before the tag is available. Verify HEAD before
invoking the checkout installer.
