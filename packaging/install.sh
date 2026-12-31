#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
app=com.github.anothermist.MistyMedia
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
bin="$HOME/.local/bin/misty-media"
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
install -Dm755 "$src" "$bin"
install -Dm644 ui/misty-media.svg "$data/icons/hicolor/scalable/apps/$app.svg"
install -Dm644 "$tmp/$app.desktop" "$data/applications/$app.desktop"
if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$data/applications"
fi
printf 'Installed %s\nDefault file associations are unchanged.\n' "$bin"
