#!/bin/sh
# usage: accept-on.sh <exported folder> [scenario …] — the first-visit test, then the suite on the served folder, each through the capacity gate.
here=$(cd "$(dirname "$0")" && pwd); ticket=$(dirname "$here"); live=${here%/.🧬semio/*}; bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
folder=${1:?exported folder}; shift; cd "$live"; export SEMIO_LANGUAGE=en
ask() { spare=$(repo capacity status 2>/dev/null | sed -n 's/.*, \(-\{0,1\}[0-9]*\) MB spare.*/\1/p' | head -1); got=$((${spare:-0} - 100)); [ "$got" -lt 2048 ] || got=2048; [ "$got" -ge 1024 ] || got=1024; echo "$got"; }
[ "${FIRST_VISIT:-yes}" = no ] || repo capacity run --memory="$(ask)" -- "$bun" "$ticket/acceptance/first-visit.ts" "$folder" "$ticket/🗑️generated/first-visit"
repo capacity run --memory="$(ask)" -- "$bun" "$live/🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/📜️script.ts" check "$folder" -- "$bun" "$ticket/acceptance/run.ts" "$@"
