#!/bin/sh
# 🔃️ Brings changed TypeScript paths into the build copy, bundles inside a memory reservation and, with SITE_TEST=<folder>, clones the result there. One run at a time. Usage (repo root): sh <this file> <repo-relative path>...
export LC_ALL=en_US.UTF-8; T="$(cd "$(dirname "$0")" && pwd)"; lock="$HOME/.rb/shooting.bundling"
until mkdir "$lock" 2>/dev/null; do kill -0 "$(cat "$lock/pid" 2>/dev/null)" 2>/dev/null || { sleep 2; kill -0 "$(cat "$lock/pid" 2>/dev/null)" 2>/dev/null || rm -rf "$HOME/.rb/shooting.bundling"; }; sleep 3; done
echo $$ > "$lock/pid"; trap 'rm -rf "$HOME/.rb/shooting.bundling"' EXIT INT TERM
if [ -n "${SITE_TEST:-}" ] && { [ -e "$SITE_TEST" ] || [ -L "$SITE_TEST" ]; }; then
    echo "The candidate path already exists." >&2
    exit 2
fi
for folder in "$@"; do set -- "$@" "--only=$folder"; shift; done
if [ "$#" -gt 0 ]; then
    python3 -I "$T/site-copy.py" "$@" || exit "$?"
fi
python3 -I "$T/site-stubs.py" "$HOME/.rb/shooting" >/dev/null || exit "$?"
python3 -I "$T/site-frozen-source.py" "$HOME/.rb/shooting" || exit "$?"
if [ -n "${SEMIO_SITE_SOURCE_PATCH:-}" ]; then
    python3 -I "$SEMIO_SITE_SOURCE_PATCHER" "$SEMIO_SITE_SOURCE_PATCH" "$SEMIO_SITE_SOURCE_ROOT" "$HOME/.rb/shooting" || exit "$?"
fi
repo --language=en capacity run --memory=1500 --cpu=4 -- python3 -I "$T/site-settle.py" "$HOME/.rb/shooting" || exit "$?"
if [ -n "${SITE_TEST:-}" ]; then
    mkdir "$SITE_TEST" || exit "$?"
    rsync -a "$T/🗑️generated/site/" "$SITE_TEST/" || exit "$?"
fi
