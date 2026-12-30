#!/bin/bash
# 🐚️ Bundles the shell of tonight's capture with the whole patch series against the cached engines (not tonight's engines; component modules as staged). Vite only, stopped when swap use passes 2.7 GB. Usage: site-shell-only.sh [output name] [component]... (below 🗑️generated, default s43 with every staged component; keep the name short, publish paths are bounded). SITE_PATCHES names another patch folder, for a trial build
ticket="$(cd "$(dirname "$0")" && pwd)"; out="${1:-s43}"; [ $# -eq 0 ] || shift; log="$ticket/🗑️generated/$out.log"
cd "$ticket/../../../../../../.." || exit 1
[ -e "$ticket/🗑️generated/$out" ] && { echo "exists: $out"; exit 1; }
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
swap() { sysctl -n vm.swapusage | awk '{sub(/M/,"",$6); print int($6)}'; }
[ "$(swap)" -lt 2700 ] || { echo "swap $(swap) MB"; exit 1; }
engines="$ticket/🗑️generated/engines-cached"
"$bun" "$ticket/site-cached-engines.ts" "$engines" || exit 1
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OWNED_SOURCE_SNAPSHOT="${SITE_CAPTURE:-$HOME/.l/3f08/c/7bc6452f715a}" SEMIO_SITE_PATCHES="${SITE_PATCHES:-$ticket/shell-release}" SEMIO_SITE_ENGINE_PRODUCTS="$engines"
# A ticket scratch folder is too long for the patch overlay (256 characters), so the site script uses the temporary directory.
unset SEMIO_TICKET_DIR
set -m
BUN_OPTIONS="--preload=$ticket/site-cached-engines-hook.ts" repo ./📜️script.ts site procedural trial "$ticket/🗑️generated/$out" "$@" > "$log" 2>&1 &
build=$!; peak=0
while kill -0 "$build" 2>/dev/null; do
  used=$(swap); [ "$used" -gt "$peak" ] && peak=$used
  [ "$used" -lt 2700 ] || { echo "stopped: swap $used MB"; kill -TERM -- "-$build"; break; }
  sleep 3
done
wait "$build"; status=$?; echo "exit $status, peak swap $peak MB"
grep -v '^\[capacity\] waiting\|^Waiting\|^\[script\]\|didn.t resolve at build time' "$log" | grep . | tail -30 | cut -c1-400; exit $status
