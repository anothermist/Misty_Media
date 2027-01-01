#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
app=com.github.anothermist.MistyMedia
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
bin="$HOME/.local/bin/misty-media"
privilege=
case "${1:-}" in
    --system)
        shift
        bin=/usr/local/bin/misty-media
        data=/usr/local/share
        if [ -z "${DESTDIR:-}" ] && [ "$(id -u)" != 0 ]; then
            command -v sudo >/dev/null || { echo 'Missing dependency: sudo' >&2; exit 1; }
            privilege=sudo
        fi ;;
    --user) shift ;;
    -*) echo 'Usage: sh packaging/install.sh [--system|--user] [binary]' >&2; exit 2 ;;
esac
[ "$#" -le 1 ] || exit 2
case "$bin" in
    *[!a-zA-Z0-9_./-]*) echo "Unsupported special characters in installation path" >&2; exit 1 ;;
esac
if [ "$#" = 0 ]; then
    cargo build --release --locked
    src=${CARGO_TARGET_DIR:-target}/release/misty-media
else
    src=$1
fi
test -x "$src"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sed "s|^Exec=misty-media |Exec=$bin |" "packaging/$app.desktop" >"$tmp/$app.desktop"
if command -v desktop-file-validate >/dev/null; then
    desktop-file-validate "$tmp/$app.desktop"
fi
$privilege install -Dm755 "$src" "${DESTDIR:-}$bin"
$privilege install -Dm644 ui/misty-media.svg "${DESTDIR:-}$data/icons/hicolor/scalable/apps/$app.svg"
$privilege install -Dm644 "$tmp/$app.desktop" "${DESTDIR:-}$data/applications/$app.desktop"
if [ -z "${DESTDIR:-}" ] && command -v update-desktop-database >/dev/null; then
    $privilege update-desktop-database "${DESTDIR:-}$data/applications"
fi
printf 'Installed %s\nDefault file associations are unchanged.\n' "${DESTDIR:-}$bin"
