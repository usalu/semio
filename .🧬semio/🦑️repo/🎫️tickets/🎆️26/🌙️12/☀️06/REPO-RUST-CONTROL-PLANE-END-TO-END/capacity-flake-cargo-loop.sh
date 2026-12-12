#!/usr/bin/env bash
set -u
R=${REPO_BIN:-/private/tmp/claude-501/s/488466868768/scratchpad/t/debug/repo}
N=${1:-24}; P=${2:-12}; OUT=${3:-/private/tmp/claude-501/s/488466868768/scratchpad/cargo-loop}
rm -rf "$OUT"; mkdir -p "$OUT"
export R OUT CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER=
one(){ "$R" cargo --store=shared --configuration=prototype -- locate-project >"$OUT/$1.log" 2>&1; echo $? >"$OUT/$1.rc"; }
export -f one
seq 1 "$N" | xargs -P "$P" -I{} bash -c 'one {}'
fail=0; for f in "$OUT"/*.rc; do [ "$(cat "$f")" = 0 ] || { fail=$((fail+1)); echo "FAIL $f"; grep -v '^\[impl' "${f%.rc}.log" | cut -c1-300 | tail -4; }; done
echo "runs=$N failures=$fail"; [ "$fail" = 0 ]
