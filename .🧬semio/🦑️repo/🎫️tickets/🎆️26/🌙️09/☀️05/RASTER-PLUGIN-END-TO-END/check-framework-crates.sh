#!/usr/bin/env bash
# Usage: check-framework-crates.sh <check|test> <log-name> <manifest> <crate> [<crate>...] [-- <test filter>]
# Like check-raster-crates.sh for crates of another workspace; <manifest> is relative to the repository root.
cd "$(dirname "$0")/../../../../../../.." || exit 2
verb=$1; name=$2; manifest=$3; shift 3
ticket=$(cd "$(dirname "$0")" && pwd); mkdir -p "$ticket/🗑️generated"; log="$ticket/🗑️generated/$name.txt"
packages=(); filter=()
while [ $# -gt 0 ]; do
  if [ "$1" = "--" ]; then shift; filter=(-- "$@"); break; fi
  packages+=(-p "$1"); shift
done
[ "$verb" = check ] && flags=(--all-targets --keep-going) || flags=(--no-fail-fast --lib)
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
repo capacity run --memory=1024 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- "$verb" "${flags[@]}" --manifest-path "$manifest" "${packages[@]}" ${filter[@]+"${filter[@]}"} > "$log" 2>&1
rc=$?
grep -aE -A6 '^error(\[E|: )' "$log" | cut -c1-240 | head -120
grep -aE '^test .*FAILED|^test result' "$log" | sort | uniq -c | head -60
echo "end rc=$rc log=$log"
exit $rc
