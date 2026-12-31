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
