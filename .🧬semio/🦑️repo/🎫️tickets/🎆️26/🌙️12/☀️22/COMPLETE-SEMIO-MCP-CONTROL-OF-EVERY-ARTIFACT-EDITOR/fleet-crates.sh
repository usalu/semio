#!/bin/bash
# 🧩️ Checks named crates of live-next on a worker of its line: bash fleet-crates.sh <name of the round> <workspace> <native|wasm32-wasip2> <crate,…> [digest]. Copies live-next unless a digest is given, marked while it copies, also between the writers of plugin-errors.md, whose line is put back; prints the errors by crate. TESTS=1 also checks the test code.
T="$(cd "$(dirname "$0")" && pwd)"; N="$1"; W="$2"; A="$3"; C="$4"; D="$5"; G="$T/🗑️generated/fleet"; cd "$T/../../../../../../.." || exit 1
L="$G/crates-$N.log"; O=".cache/f/remote-operations/day/crates-$N"; S=.cache/native-mcp/live-next
if [ -z "$D" ]; then
  FLEET_WORKERS="${WORKERS:-g1-m02 g1-m18 g1-m07}" python3 "$T/fleet-try.py" --await 240 || { echo "no worker had room"; exit 75; }
  before="$(head -1 "$T/report-live-tree.md" | sed -E 's/^\*\*live-next: (.*)\*\* \([^()]*\)$/\1/')"
  case "$before" in free*|"in use: several agents correct"*) python3 "$T/next-state.py" "in use: fleet session copies" "$before";; esac
  head -1 "$T/report-live-tree.md" | grep -q 'fleet session copies' || { echo "live-next is not free: $(head -1 "$T/report-live-tree.md")"; exit 9; }
else S="$D"; fi
t=(); [ "$A" = native ] || t=("--target=$A")
FLEET_WORKERS="${WORKERS:-g1-m02 g1-m18 g1-m07}" python3 "$T/fleet-try.py" "$L" "${MINUTES:-180}" cargo carried --source="$S" --action=check --configuration=prototype "${t[@]}" --packages="$C" --lib ${TESTS:+--tests} --output="$O" "$W" &
run=$!
digest() { grep -m1 -aoE 'source: sent.*--source=[0-9a-f]{64}' "$L" 2>/dev/null | grep -oE '[0-9a-f]{64}$'; }
if [ -z "$D" ]; then
  carried() { tail -n 40 "$L" 2>/dev/null | awk '/source: pack [0-9]+ of [0-9]+ sent/{done=($3==$5)} /^== /{done=0} END{exit !done}'; }
  until [ -n "$(digest)" ] || carried || ! kill -0 $run 2>/dev/null; do sleep 2; done
  case "$before" in free*) before="free: the fleet session has its copy";; esac
  python3 "$T/next-state.py" "$before" "fleet session copies"; echo "copy ${D:-$(digest)} read $(date +%T)"
fi
wait $run; echo "exit $? $(date +%T)"
python3 "$T/fleet-errors.py" .cache/native-mcp/live-next "$C" "$O/cargo.log"
