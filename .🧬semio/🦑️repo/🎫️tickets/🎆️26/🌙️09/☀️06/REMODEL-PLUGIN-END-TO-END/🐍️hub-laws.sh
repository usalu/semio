#!/bin/sh
# ⚖️ Hub laws of ~/.rb/rm: builds the test programs under the ticket build lock with two jobs, then runs the referenced payload and check-in laws without it. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
out="$T/🗑️generated/hub-laws"
mkdir -p "$out"
trap 'exit 143' TERM INT
run() {
  name="$1"; shift
  CARGO_BUILD_JOBS=2 sh "$T/🐍️cargo-hub-test.sh" test --no-run "$@" > "$out/$name-build.log" 2>&1
  code=$?
  [ "$code" -ge 128 ] && { echo "$name: build stopped"; exit "$code"; }
  [ "$code" = 0 ] || { echo "$name: build failed"; grep -E "^error" "$out/$name-build.log" | sort | uniq -c | head -40; return 1; }
  program="$(sed -n 's/^ *Executable .*(\(.*\))$/\1/p' "$out/$name-build.log" | head -1)"
  cp -c "$program" "$out/$name" || return 1
  echo "$name: built $(date +%T)"
}
laws() {
  name="$1"; shift
  (cd "$HOME/.rb/rm/🌎️hub/📦️packages/🦀️rust" && "$OLDPWD/$out/$name" "$@" --test-threads=2) > "$out/$name-laws.log" 2>&1
  code=$?
  grep -E "^test |test result|panicked" "$out/$name-laws.log" | tail -40
  return "$code"
}
status=0
run authority -p semio-hub-artifact-authority --lib && laws authority check_in || status=1
run hub -p semio-hub --bin os-hub && laws hub referenced_payloads check_in || status=1
df -h . | tail -1
exit $status
