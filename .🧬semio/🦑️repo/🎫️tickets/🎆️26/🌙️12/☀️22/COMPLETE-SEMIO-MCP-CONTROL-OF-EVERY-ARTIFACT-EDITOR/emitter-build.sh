#!/bin/sh
# 🖨️ The descriptor emitter of one tree in small memory requests: sh emitter-build.sh <tree> <request MB> <compiler limit MB> [heavy crate …]
# Everything that fits the limit is compiled (--keep-going); a crate that passes it is ended and listed as killed in 🗑️generated/catalog/rustc-peaks.txt, to be built alone with its own request (name it and give its numbers).
T="$(cd "$(dirname "$0")" && pwd)"; C=/Users/ueli/Documents/semio/.cache/native-mcp; tree="$1"; request="$2"; limit="$3"; shift 3
mkdir -p "$T/🗑️generated/catalog"
export GATE_LOG="$T/🗑️generated/catalog/rustc-peaks.txt" GATE_LIMIT_MB="$limit" GATE_ALLOW="$*"
BUN="$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
ARGS="$("$BUN" "$T/emitter-args.mjs" "$tree" "$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc")" || exit 1
IFS='
'
set -- $ARGS
unset IFS
NATIVE_FIRST=1 NATIVE_NEXT=1 NATIVE_SOURCE="$tree" NATIVE_WRAPPER="$T/rustc-gate.py" NATIVE_RESERVE="$request" NATIVE_JOBS=1 NATIVE_LINK_JOBS=1 /usr/bin/time -l sh "$T/native-cargo.sh" "$@" --target-dir "$C/models/t-next" --config "build.build-dir=\"$C/models/b-next\""
code=$?; echo "exit $code"; exit $code
