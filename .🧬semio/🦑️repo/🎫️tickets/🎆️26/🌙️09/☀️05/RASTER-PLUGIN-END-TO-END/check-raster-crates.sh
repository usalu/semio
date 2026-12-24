#!/usr/bin/env bash
# Usage: check-raster-crates.sh <check|test> <log-name> <crate> [<crate>...] [-- <test filter>]
# RASTER_SOURCES=<folder> builds the frozen copy made by freeze-sources.py instead of the live tree.
# RASTER_TARGETS=lib checks the libraries only, without the test targets that ask for several GB.
# RASTER_FLEET=on lets compiler steps run on free fleet machines and reads their cache. The capacity grant allows cargo one job (-j 1), whatever --parallelism says.
# `all` instead of crates takes the whole raster workspace. Crate names may drop the prefix `semio-s-artifact-raster-`. Waits in the machine-wide capacity queue.
cd "$(dirname "$0")/../../../../../../.." || exit 2
verb=$1; name=$2; shift 2
ticket=$(cd "$(dirname "$0")" && pwd); kept="$ticket/🗑️generated/$name.txt"; log=$(mktemp)
packages=(); crates=(); filter=()
while [ $# -gt 0 ]; do
  if [ "$1" = "--" ]; then shift; filter=(-- "$@"); break; fi
  case "$1" in all) packages+=(--workspace);; semio-*) packages+=(-p "$1"); crates+=("$1");; *) packages+=(-p "semio-s-artifact-raster-$1"); crates+=("semio-s-artifact-raster-$1");; esac; shift
done
manifest="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
[ ${#crates[@]} -eq 0 ] || manifest=$(python3 "$ticket/workspace-of-crates.py" "${crates[@]}") || exit 2
[ -z "${RASTER_SOURCES:-}" ] || manifest="$RASTER_SOURCES/$manifest"
flags=(); [ "$verb" = check ] && flags=("$([ "${RASTER_TARGETS:-all}" = lib ] && echo --lib || echo --all-targets)" --keep-going) || flags=(--no-fail-fast --lib)
[ "${RASTER_FLEET:-off}" = on ] && export SEMIO_OFFLOAD=distribute || export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
export RUST_MIN_STACK=67108864
repo capacity run --memory=${RASTER_MEMORY:-1280} --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- "$verb" "${flags[@]}" --manifest-path "$manifest" "${packages[@]}" ${filter[@]+"${filter[@]}"} > "$log" 2>&1
rc=$?
grep -aE -A6 '^error(\[E|: )' "$log" | cut -c1-240 | head -120
grep -aE '^test .*FAILED|^test result' "$log" | sort | uniq -c | head -60
mkdir -p "$ticket/🗑️generated"; mv "$log" "$kept"
echo "end rc=$rc log=$kept"
exit $rc
