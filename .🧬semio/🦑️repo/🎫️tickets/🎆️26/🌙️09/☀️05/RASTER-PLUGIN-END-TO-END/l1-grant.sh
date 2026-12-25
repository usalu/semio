#!/usr/bin/env bash
# Usage: l1-grant.sh. Checks the crates of exhausted-item-grant.patch in /private/tmp/l1, then runs the patch's tests. Needs a build slot.
ticket=$(cd "$(dirname "$0")" && pwd); cd "$ticket/../../../../../../.." || exit 2
M=/private/tmp/l1/Cargo.toml; out="$ticket/🗑️generated"; mkdir -p "$out"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
run() {
  name=$1; shift
  repo capacity run --memory=1280 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- "$@" > "$out/$name.txt" 2>&1; rc=$?
  grep -aE -A8 '^error(\[E|: )' "$out/$name.txt" | cut -c1-240 | head -80
  grep -aE '^test .*(starv|no_item|cannot_reach|FAILED)|^test result|panicked' "$out/$name.txt" | cut -c1-240 | head -30
  echo "$name rc=$rc log=$out/$name.txt"; return $rc
}
run l1-grant-check check --lib --keep-going --manifest-path "$M" -p semio-framework-actor-job-state -p semio-plugin-reactor-receiving-completed -p semio-plugin-ownership -p semio-plugin-decl-app -p semio-plugin-original-actor-context || exit 1
run l1-grant-ownership test --no-fail-fast --lib --manifest-path "$M" -p semio-plugin-ownership -- original_lifecycle native_source
run l1-grant-receiving test --no-fail-fast --lib --manifest-path "$M" -p semio-plugin-tests-05-3 -- original_completed
