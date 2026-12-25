#!/usr/bin/env bash
# usage: check.sh <log name> <verb> <manifest> <crate>... 
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated"
log="$G/l3-$1.txt"; verb=$2; manifest=$3; shift 3
p=(); for c in "$@"; do case "$c" in semio-*) p+=(-p "$c");; *) p+=(-p "semio-framework-$c");; esac; done
cd /private/tmp/l3 || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
flags=(--lib --keep-going); [ "$verb" = test ] && flags=(--no-fail-fast)
repo capacity run --memory=1280 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- "$verb" "${flags[@]}" --manifest-path "$manifest" "${p[@]}" > "$log" 2>&1
rc=$?
echo "rc=$rc $(date +%T)"
grep -aE -A8 '^(error|warning: unused)(\[E[0-9]+\])?:' "$log" | cut -c1-220 | head -80
grep -aE '^test .*FAILED|^test result' "$log" | sort | uniq -c | head -30
