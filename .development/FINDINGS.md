# Environment

- Rust: 1.100.1
- Cargo: 1.100.1
- Git: 2.98.0
- MPV: installed
- Clapper: installed
- VLC: not installed
- MediaInfo: installed
- FFprobe: installed
- FFmpeg: installed

## Reference project

~/Projects/Misty_Bridge

UI reference:
- desktop/ui/bridge-style.slint
- desktop/ui/settings.slint
- desktop/ui/styles/misty/
- desktop/ui/styles/common/
- desktop/ui/styles/interfaces/

The reference repository is clean and synchronized.

Existing HDR scripts must be configured by the user.
Their exact paths have not been identified.

## Source inspection

- Media main 22e591a contains the planning checkpoint and GPLv3 license.
- Bridge 03bd795, desktop 0.0.6 uses Rust 2024, Slint 1.19.1,
  winit 0.30 integration, a build script, modular Rust and a small worker pool.
- desktop/ui/bridge-style.slint defines 36 px rows, 24 px headers, 8/4 px
  gaps, 3/4 px radii. styles/misty/styling.slint uses black, #080808,
  #101010, #414141 and a system accent with #60cdff fallback.
- The build host is separate from the desktop. Rust 1.101, MediaInfo,
  ffmpeg and ffprobe are available. There is no live GNOME session.

## Playback and probes

- MPV 0.40 accepted an inherited Unix socket pair on stdin via
  --input-ipc-client=fd://0. With lavf, the generated MKV exposed video
  (ff-index 0, ID 1) and audio (1, 1) and (2, 2) through track-list.
  Match by type and ff-index. Never pass a Matroska ID as aid or sid.
- Reference https://mpv.io/manual/stable/ (JSON IPC and track-list).
- VLC 3 src/libvlc-module.c defines audio-track and sub-track and distinct ID
  options. No runtime mapping verified. Standard MPRIS TrackList represents
  the queue, not embedded streams. Never guess from player-global metadata.
- Build host has system fontconfig runtime without pkg-config metadata.
  A local build-only pkg-config entry points at the installed library.
  Xvfb socket creation is unavailable. Use offscreen Slint rendering.
- Clapper src/bin/clapper-app/clapper-app-application.c registers
  --new-window and supports handing off to the primary GApplication.
  It has no verified embedded-track selector. Do not supervise a desktop
  handoff as if its process lifetime were the playback lifetime.

Real MPV 0.40 with --vo=null --ao=null accepted the second audio track
and first subtitle on the generated MKV, reported position and EOF. The
test uses stub HDR scripts. Failure, stop, duplicate ownership and stale
marker recovery passed. Offscreen rendering exposed clipped multiline cells.

Stress tests of the original HDR lifecycle had 5 intermittent failures in
30 rounds. A fork may briefly inherit a duplicate lock descriptor. Explicitly
unlock before close. Retry only ETXTBSY on launch, never a nonzero exit.
The 240 x 160 image test revealed unwanted preview upscaling. Bound each
axis by its source size. Distinguish CRLF from progress rewrites.

After the explicit unlock change, all 60 repetitions of the five parallel
fixture tests passed. The real MPV test used null outputs. The controller
accepted subtitle Off, observed progress and enabled Delete only after Stop.
Replacing that file before confirmation was rejected. The isolated GIO
test verified the original test bytes in Trash. ExifTool 13.25 extracted
the expected camera model from a generated JPEG.

## VLC verification

VLC 3.0.24 with dummy output and a generated Matroska sample switched
from AAC and SRT to FLAC and ASS using per-type zero-based ordinals.
The decoder log showed faad/subsdec for 0/0 and flac/libass for 1/1.
With --no-spu, no subtitle decoder was created. This only verifies
Matroska sample order. Gate controls on both probes agreeing.
Clapper was present for icon discovery but GTK could not open a display.

The final debug and release builds share the locked dependency set. The
staged release executable matched the compiled binary byte for byte.
desktop-file-validate accepted the desktop entry. The cache included MKV,
JPEG and MP3, and a pre-existing default association file stayed unchanged.
The final UI screenshot includes MPV, Clapper and VLC icons discovered from
the installed test packages. Clapper still needs a graphical session test.

## Release 0.0.1
The application lives on development/media-inspector. Target the tested commit explicitly when creating the release. Main has no installer at this checkpoint.

Keep console auto-scroll inside the conditional TextEdit. The outer window cannot reference an ID in the conditional subtree. Snapshots verified at 960x620 and 1250x824.

## Automatic selection review
High impact: MPV checked command success without reading selected IDs. Stream
indices could be negative, repeated or exceed Slint's i32. A symlink
had no identity guard between probing and HDR launch. Configuration rewrites
dropped unknown keys. Saving any dialog reset the active launcher. An image
incorrectly gained an empty audio panel. The property popup could hide Stop.

The first keyboard test failed because the modal did not move focus onto
the switch. Automatic focus now permits Space, Tab, typing a language.
UI writes previously performed fsync on the main thread. The worker now
locks the whole read-modify-write, reloads the latest config and changes
only one section. Concurrent test edits retained both preference sections.
A generated MKV with an English first audio track, Russian second audio
and Russian Full subtitle resolved through Config, normalized metadata
and MPV IPC to aid 2 and sid 1. MPV accepted both before playback.

## Version 0.0.3
The desktop file and scalable icon already shared a name. The window lacked both an explicit icon and a matching XDG application ID. Slint 1.19.1 maps set_xdg_app_id to both Wayland and X11 via the winit backend. Bind before the first window. Slint offers the royalty-free desktop license with attribution through AboutSlint.

Both published tags v0.0.1 and v0.0.2 contain GPLv3. See sections 2, 7
and 10. Do not append use restrictions to GPLv3 or rewrite published tags.
The alternate license is limited to material the licensor controls.
The debug application sent xdg_toplevel.set_app_id with the desktop file
stem on a private test WAYLAND_SOCKET. This checks the compiled winit path
without a live GNOME desktop. The GTK 3 test found the local SVG at 32,
64 and 128 px and PNG at 256 px, including after reinstall.

The release build also sent the expected ID over WAYLAND_SOCKET.
The isolated test connection had no session bus or desktop settings portal.
The installed binary, both icons, desktop entry and license passed validation
after an in-place upgrade and a second installation. The bootstrap fixture
used a local Git URL substitution and passed an existing build to the real
packaging installer. The published commit and its installer were checked
through GitHub independently.
