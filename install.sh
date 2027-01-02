#!/bin/sh
set -eu
case "${1:---system}" in
    --system|--user) scope=${1:---system} ;;
    *) echo 'Usage: sh install.sh [--system|--user] [commit]' >&2; exit 2 ;;
esac
[ "$#" -le 2 ] || exit 2
if [ "$#" = 2 ]; then
    if [ "${#2}" != 40 ] || ! printf '%s' "$2" | LC_ALL=C grep -Eq '^[0-9a-f]{40}$'; then
        echo 'Expected a full lowercase Git commit ID.' >&2
        exit 2
    fi
fi
if [ "$(id -u)" = 0 ]; then
    echo 'Run as a regular user. System installation uses sudo after compilation.' >&2
    exit 1
fi
for tool in git cargo; do
    command -v "$tool" >/dev/null || { echo "Missing dependency: $tool" >&2; exit 1; }
done
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
tag=v0.0.3
repo=https://github.com/anothermist/Misty_Media.git
if [ "$#" = 2 ]; then
    git init -q "$tmp/source"
    cd "$tmp/source"
    git fetch --depth 1 --no-tags "$repo" "$2"
    git checkout -q --detach FETCH_HEAD
    test "$(git rev-parse HEAD)" = "$2"
else
    git clone --depth 1 --branch "$tag" "$repo" "$tmp/source"
    cd "$tmp/source"
    git describe --tags --exact-match --match "$tag" HEAD >/dev/null
fi
sh packaging/install.sh "$scope"
