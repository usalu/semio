#!/usr/bin/env bash
set -u
R=${REPO_BIN:-/private/tmp/claude-501/s/488466868768/scratchpad/t/debug/repo}
N=${1:-30}; P=${2:-6}; OUT=${3:-/private/tmp/claude-501/s/488466868768/scratchpad/loop}
rm -rf "$OUT"; mkdir -p "$OUT"
export R OUT
seq 1 "$N" | xargs -P "$P" -I{} sh -c '"$R" capacity run --memory=512 -- true >"$OUT/{}.log" 2>&1; echo $? >"$OUT/{}.rc"'
fail=0; for f in "$OUT"/*.rc; do [ "$(cat "$f")" = 0 ] || { fail=$((fail+1)); echo "FAIL $f"; tail -3 "${f%.rc}.log"; }; done
echo "runs=$N failures=$fail"; [ "$fail" = 0 ]
