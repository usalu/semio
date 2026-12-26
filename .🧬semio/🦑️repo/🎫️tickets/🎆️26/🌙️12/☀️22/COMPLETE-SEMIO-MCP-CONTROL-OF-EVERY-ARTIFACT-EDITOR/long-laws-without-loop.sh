#!/bin/sh
# ⏱️ Whether the three long actor-input tests end without the input loop: takes the loop out, builds the test program, runs each test
# under a five minute limit, and puts the loop back. Inside the held turn. Log: 🗑️generated/integration/long-laws-without-loop.log
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/integration/long-laws-without-loop.log"
P="$PWD/.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/📦️packages/🦀️rust"
python3 "$T/loop-slice-remove.py" || exit 1
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --no-run --offline --manifest-path "${P#"$PWD/.cache/native-mcp/src/"}/Cargo.toml" --lib >"$O" 2>&1; built=$?
if [ "$built" -eq 0 ]; then
  bin="$(grep -o 'Executable.*(.*)' "$O" | tail -1 | sed 's/.*(\(.*\))/\1/')"
  for n in bounded_actor_input_admission compact_job_source mcp_instance_open_admits; do
    start=$(date +%s); ( cd "$P" && perl -e 'alarm 180; exec @ARGV' "$bin" "$n" ) 2>&1 | grep -E "^test |test result|panicked" >>"$O"; echo "$n: $(($(date +%s) - start)) s" >>"$O"
  done
fi
python3 "$T/loop-slice-apply.py" || exit 1
echo "== without loop"; grep -E "^test |: [0-9]+ s$|panicked|^error" "$O"
W="$T/🗑️generated/integration/loop-laws-all.log"
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --no-run --offline --manifest-path "${P#"$PWD/.cache/native-mcp/src/"}/Cargo.toml" --lib >"$W" 2>&1 || { grep -E "^error" "$W" | head; exit 1; }
bin="$(grep -o 'Executable.*(.*)' "$W" | tail -1 | sed 's/.*(\(.*\))/\1/')"; start=$(date +%s)
( cd "$P" && perl -e 'alarm 240; exec @ARGV' "$bin" ) >>"$W" 2>&1; code=$?
echo "== with loop: exit $code after $(($(date +%s) - start)) s"; grep -E "^test |test result|panicked" "$W" | grep -v " ok$"; grep -cE "^test .* ok$" "$W"
exit "$built"
