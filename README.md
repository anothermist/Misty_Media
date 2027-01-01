# Misty Media

Inspect local video, audio and image files before choosing an application.
The Rust and Slint window follows the compact OLED layout of Misty Bridge.
Opening a file never starts playback or switches HDR.

**No Anthropic, No Claude.** See [License](#license) for the terms covering
original Misty Media material and the notice for all earlier versions.

![Misty Media inspector with a sample UHD video](docs/inspector.png)

Slint rendered this example from test metadata. Launcher availability and
icons depend on the applications installed on your desktop.
The **About** button next to Console shows the [installed version and license](docs/about.png).

## Run on Linux

Use a recent Rust toolchain with Cargo, a C linker, pkg-config and Fontconfig
development files. Slint 1.19.1 uses winit with Wayland or X11 and software
rendering. The file chooser uses the desktop portal.

- Install FFmpeg (including ffprobe) and MediaInfo CLI for complete inspection.
  Either probe can supply partial information. FFmpeg creates image previews.
  ExifTool adds EXIF and embedded color profile details when available.
- Install your preferred players and viewers. MPV supports interactive track
  selection. VLC supports verified Matroska layouts. GIO handles desktop entries and Trash.

From the checkout, start the inspector with the following commands.

```sh
# Run on (DESKTOP)
cargo build --locked
cargo run --locked
```

Use **Open**, drop a file onto the window or pass one or more local
paths after `--`. Each command-line path opens its own inspector. Click a
property value to read long text. Resolution classes use the longer and
shorter raster edges to accommodate portraits and cropped films. The exact
pixel size appears below the class. Unknown properties stay empty or show
a dash.

## Install version 0.0.3 from GitHub

Version 0.0.3 adds audio and subtitle examples, gives the running window
the same identity as the GNOME launcher and installs both SVG and PNG icons.
The installer preserves your settings and default applications.

Install Git, curl and the build requirements above. Quit running instances
and run this as a regular user. This command pins the 0.0.3 source commit
and works before the version tag is published. The installer checks the
commit ID, builds in a temporary directory with Cargo.lock and uses sudo
only for the final system installation. The first build can take several minutes.

```sh
# Run on (DESKTOP)
(
    set -eu
    rev=d7c67c8c50755d0d690d2033419f3df1558a4c49
    script=$(mktemp)
    trap 'rm -f "$script"' EXIT
    curl -fsSL "https://raw.githubusercontent.com/anothermist/Misty_Media/$rev/install.sh" -o "$script"
    sh "$script" --system "$rev"
    /usr/local/bin/misty-media --version
)
```

Omitting the commit argument selects the `v0.0.3` tag once published.
For a per-user installation use `--user` and verify with
`"$HOME/.local/bin/misty-media" --version`.
System files go under `/usr/local/bin`, `/usr/local/share/applications`
and `/usr/local/share/icons/hicolor`. The launcher ID is
`com.github.anothermist.MistyMedia`. Fully quit older windows after upgrading
so the new process can supply this ID. A previous user installation
can take precedence. Check `type -a misty-media` if you see an older version.
Neither mode changes default MIME associations.

## Desktop integration from a checkout

```sh
# Run on (DESKTOP)
sh packaging/install.sh
```

This builds the release binary and installs it in `~/.local/bin` along with
a per-user desktop entry and icon under the XDG data directory. Supply an
existing executable as the first argument to skip compilation. For example,
use `sh packaging/install.sh target/debug/misty-media` after a standard debug
build. Choose **Open With → Misty Media** in Files. The installer leaves
default applications unchanged.

## Launchers and playback

The three gears configure independent slots for video, audio and images.
Select an application or enter an absolute path to a trusted executable.
Clear the override to use the dropdown. The file is passed as one argument.
A wrapper must run its player in the foreground, ideally with `exec`.
Shell fragments and tilde expansion are unsupported.

| Launcher | Control and feedback | Automatic HDR |
| --- | --- | --- |
| MPV | Private JSON IPC, position, duration, hardware decode, dropped frames, tracks and end reason | Yes |
| Clapper | New window and process output. It can forward files to another instance | No |
| VLC | Matroska track selection, process output, Stop and exit on completion | Yes |
| Desktop entry | GIO handoff with no reliable ownership of playback | No |
| Foreground executable | Process output, exit status and Stop | Yes for video |

Click the player name to activate its controls. Choose one row per stream type,
**Auto** to apply saved rules or **Off** for subtitles. Auto leaves the
choice to the player until you enable preferences. The highlighted row and
the reason above it show the requested choice. Click another launcher to
see whether it supports track selection.

### Automatic selection

The [Audio preferences](docs/audio-preferences.png) and
[Subtitle preferences](docs/subtitle-preferences.png) gears are independent.
Select a supported player, turn on **Select tracks automatically**, enter
languages in priority order and click **Save**. Use two or three letter
codes. The first eligible language wins. Region
suffixes and common ISO 639 aliases are normalized. Leave the list empty
to accept any language or use `und` for missing language tags.

Examples appear in the dialogs without changing the saved rules.

| Setting | Example | Effect |
| --- | --- | --- |
| Audio languages | `ja, jpn, en, eng` | Try Japanese, then English. Duplicate codes are merged on save. |
| Preferred title | `full` | Prefer an audio title containing this text. This field only ranks audio. |
| Subtitle languages | `en, eng` | Both codes match English. |
| Subtitle options | Full · Avoid SDH · Player default | Prefer full subtitles without hearing-impaired captions. Let the player decide if none qualify. |

- Audio can exclude commentary and audio description. A matching title
  fragment or dubbing studio is preferred within the language. Default
  flags break ties before file order. Optionally try a flagged default
  in another language if no preferred language matches. With no suitable
  track, the player chooses, so it may still pick an excluded track.
- Subtitles start in **Full** mode. Select **Forced** for forced dialogue
  or signs. A positive Forced flag or an explicit title can identify Forced.
  Full requires an explicit title. Default, SDH and an unset Forced flag
  never prove Full. Conflicting or unclear types are skipped. SDH is a
  preference within the requested type. Equal matches use the default flag
  then stream order. If no track qualifies, **Off** disables subtitles.
  **Player default** hands control back to the player, which may choose
  any track.
- For a Russian dub and complete Russian subtitles enter `rus` in both
  dialogs, choose **Full** and keep **If no match** on **Off**.
- A manual row or **Off** takes precedence for the current file until
  **Auto** is clicked or a new file opens. Saving preferences keeps the
  current manual choice. **Reset** edits the draft. **Save** persists it
  and **Cancel** discards it. Unsupported launchers use their own defaults.

MPV uses the lavf demuxer and a paused start for explicit requests. Playback resumes after Misty Media reads back the selected IDs matched by
type and FFmpeg index. Ambiguous mappings fail with an error.

VLC controls are enabled for Matroska files when MediaInfo and ffprobe
agree on the order of identified audio and subtitle streams. VLC uses the
position within each type. The adapter was tested with VLC 3.0.24. Other
launchers retain their defaults.

Use **Console** at the top right to open the [playback log](docs/console.png).
Choose **Inspector** to return. Audio and subtitle lists scroll independently.
The HDR format describes the file, not the active display mode.

The console keeps up to 400 lines and 64 KiB of text. Excess messages may be
dropped during heavy output. **Copy** uses the desktop clipboard. After an
interruption of supervised playback, **Delete** appears once the player
exits. Confirm **Move to Trash** separately. The program checks for changes
to the file since inspection, including replacement with a symlink. A failed
Trash operation never falls back to permanent deletion.

## HDR

![HDR configuration dialog](docs/hdr.png)

Under **HDR settings**, browse to two trusted executable scripts. They run
without arguments and must return zero within 15 seconds. **Run** executes
the selected script immediately, even before saving. Enable automatic
switching only when both paths work. Manual runs are independent of playback.

Automatic HDR is opt-in. PQ, HDR10, HDR10+, HLG and Dolby Vision trigger it for
video. Ten-bit pixels and wide gamut alone do not. Unsupported handoffs are
blocked when automatic switching would be required. Use MPV or a supervised
foreground script in that case.

An exclusive lock prevents competing automatic sessions. The disable script
runs after completion, Stop, player failure, graceful application shutdown or
a failed enable attempt that could have changed the display. Make both scripts
idempotent. A power loss or forced kill can prevent cleanup. If the pending
marker remains, check that playback has ended and click **Run** beside
**Disable**. Successful cleanup clears the marker. The script exit status
cannot prove that the physical display changed mode.

Settings live in `$XDG_CONFIG_HOME/misty-media/settings.toml` with the usual
`~/.config` fallback. Script paths, runtime locks and markers remain local.

## Verify

```sh
# Run on (DESKTOP)
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored
cargo build --locked
cargo build --release --locked
sh tests/install.sh
```

The extended tests use FFmpeg, MediaInfo, ExifTool, GIO, GNU timeout, MPV
and VLC 3 with dummy audio and video outputs. To run the extended set on
a system without VLC or ExifTool, use
`cargo test --locked -- --include-ignored --skip real_vlc_mkv --skip embedded_exif`. They create disposable media and mock scripts.
The Trash test uses its own temporary home. No hardware HDR commands or
user scripts are needed. See [.development/RESUME.md](.development/RESUME.md)
for validation and remaining workstation checks.

When Python GObject and GTK 3 are installed, the installer test also checks
GIO application discovery and loads the launcher icon at 32, 64, 128 and
256 pixels. The test uses an isolated home and preserves MIME defaults.

## License

**No Anthropic, No Claude** applies under the
[Misty Media Source License 1.0](LICENSE) to original material controlled by
the licensor. It prohibits use by or on behalf of Anthropic and submitting
covered material to Claude, including Claude Code and integrations. Personal
media files are outside the scope of these terms. Read the complete license
with `misty-media --license` or in the installed `share/doc/misty-media/LICENSE`.

**All earlier versions**, including v0.0.1, v0.0.2 and pre-release revisions,
are also offered under these terms for material the licensor controls.
Existing [GPLv3](https://choosealicense.com/licenses/gpl-3.0/) rights remain
intact. The maintainer asks everyone using those rights to respect the same
restriction voluntarily. Historical tags remain unchanged.

Third-party components keep their own licenses. The desktop application
uses [Slint's royalty-free license 2.0](https://slint.dev/legal/royalty-free/2.0/)
with the AboutSlint widget in **About**.
