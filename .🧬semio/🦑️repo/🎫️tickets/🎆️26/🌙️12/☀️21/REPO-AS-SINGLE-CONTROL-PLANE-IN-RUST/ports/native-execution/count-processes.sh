#!/bin/sh
# 🔢️ Counts the processes a cache hit needs: the hit must restore where no process can be forked, and an executing run must fail there.
# usage: count-processes.sh <repo-cli test binary> <new scratch folder> <folder that holds node>
set -eu
[ $# -eq 3 ] || { echo "usage: $0 <test binary> <new folder> <node folder>" >&2; exit 2; }
binary=$1 folder=$2 node=$3
[ ! -e "$folder" ] || { echo "exists already: $folder" >&2; exit 2; }
mkdir -p "$folder/home" "$folder/tmp" "$folder/filled" "$folder/forbidden"
forbid='(version 1)(allow default)(deny process-fork)'

proof() {
    store=$1 filter=$2; shift 2
    env -i HOME="$folder/home" TMPDIR="$folder/tmp" PATH="$node:/usr/bin:/bin" RUSTUP_AUTO_INSTALL=0 GOTOOLCHAIN=local SEMIO_PROOF_DIRECTORY="$folder/$store" \
        "$@" "$binary" "$filter" --ignored --test-threads=1 --nocapture 2>&1
}

judge() {
    name=$1 status=$2 text=$3; shift 3
    if said=$("$@"); then actual=0; else actual=$?; fi
    printf '%s\n' "$said"
    if [ "$actual" -eq "$status" ] && printf '%s' "$said" | grep -q "$text"; then echo "PROOF ok: $name"; else echo "PROOF FAILED: $name (exit $actual)"; exit 1; fi
}

judge "fill, forks allowed: executes" 0 "1 passed" proof filled a_proof_fills_the_store
judge "hit, no fork possible: restored" 0 "1 passed" proof filled a_proof_hits_the_store /usr/bin/sandbox-exec -p "$forbid"
judge "executing run, no fork possible: fails" 101 '"failed"' proof forbidden a_proof_fills_the_store /usr/bin/sandbox-exec -p "$forbid"
