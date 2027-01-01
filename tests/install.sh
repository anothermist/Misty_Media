#!/bin/sh
# Run on (DESKTOP) after cargo build --locked.
set -eu
cd "$(dirname "$0")/.."
src=${CARGO_TARGET_DIR:-target}/debug/misty-media
test -x "$src"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
export HOME="$stage/home" XDG_DATA_HOME="$stage/data" XDG_CONFIG_HOME="$stage/config"
mkdir -p "$XDG_CONFIG_HOME"
printf '[Default Applications]\nvideo/mp4=other.desktop\n' >"$stage/defaults"
cp "$stage/defaults" "$XDG_CONFIG_HOME/mimeapps.list"
app=com.github.anothermist.MistyMedia
check_install() {
    scope=$1
    bin=$2/misty-media
    data=$3
    export DESTDIR="$stage/$scope"
    sh packaging/install.sh "$scope" "$src"
    test -x "$DESTDIR$bin"
    cmp "$src" "$DESTDIR$bin"
    cmp ui/misty-media.svg "$DESTDIR$data/icons/hicolor/scalable/apps/$app.svg"
    grep -Fx "Exec=$bin -- %f" "$DESTDIR$data/applications/$app.desktop"
    cmp "$stage/defaults" "$XDG_CONFIG_HOME/mimeapps.list"
}
check_install --system /usr/local/bin /usr/local/share
check_install --user "$HOME/.local/bin" "$XDG_DATA_HOME"
if sh install.sh --invalid 2>/dev/null; then exit 1; fi
if sh packaging/install.sh --system "$stage/missing" 2>/dev/null; then exit 1; fi
