#!/bin/sh
set -eu
case "${1:---system}" in
    --system|--user) scope=${1:---system} ;;
    *) echo 'Usage: sh install.sh [--system|--user]' >&2; exit 2 ;;
esac
[ "$#" -le 1 ] || exit 2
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
tag=v0.0.2
git clone --depth 1 --branch "$tag" https://github.com/anothermist/Misty_Media.git "$tmp/source"
cd "$tmp/source"
git describe --tags --exact-match --match "$tag" HEAD >/dev/null
sh packaging/install.sh "$scope"
