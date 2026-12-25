#!/bin/sh
# 🧱️ One build slot: checks every rewriting crate and the Puzzle 2D adapter, builds the descriptor emitter and, when the rewriting crates compile, the browser component. Prints only the errors. Run through one-cargo.sh.
ticket="$(cd "$(dirname "$0")" && pwd)"
cd "$ticket/../../../../../../.." || exit 1
export SEMIO_LANGUAGE=en
out="$ticket/🗑️generated/check-all"
mkdir -p "$out"
plugins="✏️s/🔌️plugins"
check() {
  name=$1; manifest=$2; shift 2
  echo "== $name $(date +%T)"
  repo cargo --store=shared --configuration=prototype --parallelism=3 -- check --keep-going --manifest-path "$manifest" "$@" > "$out/$name.log" 2>&1
  status=$?
  echo "== $name exit $status $(date +%T), errors: $(grep -cE '^error(\[|:)' "$out/$name.log")"
  grep -E "^error: could not compile" "$out/$name.log"
  grep -E -A6 "^error(\[|:)" "$out/$name.log" | grep -vE "^error: could not compile" | cut -c1-240 | head -"${ERROR_LINES:-260}"
  return $status
}
rewriting() {
  check rewriting "$plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.toml" --workspace
}
puzzle2d() {
  check puzzle2d "$plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.toml" -p semio-s-artifact-puzzle-2d-rewriting
}
publish() {
  name=$1
  echo "== $name $(date +%T)"
  sh "$ticket/app/build-$name.sh" > "$out/$name.log" 2>&1
  status=$?
  echo "== $name exit $status $(date +%T)"
  [ "$status" -eq 0 ] || { grep -E -A6 "^error(\[|:)|^Error|refus|Refus" "$out/$name.log" | cut -c1-300 | head -60; tail -8 "$out/$name.log" | cut -c1-400; }
  return $status
}
if [ $# -gt 0 ]; then
  for step in "$@"; do case $step in emitter | component) publish "$step" ;; *) "$step" ;; esac; done
  exit
fi
rewriting && compiled=yes
echo "== engine $(date +%T)"
sh "$ticket/engine/test.sh" locked 2>&1 | tail -30 | cut -c1-300
echo "== engine done $(date +%T)"
puzzle2d
publish emitter && [ "${compiled:-no}" = yes ] && publish component
