# Runs the turn-output crate's lib tests on a fleet worker from the live tree, retrying until a run reaches Cargo.
# sh turn-output-fleet.sh   (results: 🗑️generated/turn-output/)
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$PWD/$T/🗑️generated/turn-output"; mkdir -p "$O"
set -- any g1-m15 any g1-m21 any g1-m13 any g1-m11 any g1-m02 any g1-m07
source=.cache/native-mcp/turnout-src
for attempt in $(seq 1 36); do
  worker=$1; shift; set -- "$@" "$worker"
  echo "== attempt $attempt on $worker $(date +%H:%M:%S)"
  perl -e 'alarm 3600; exec @ARGV' repo fleet run --on="$worker" --seconds=3400 --language=en cargo carried --source="$source" --action=test --configuration=prototype --packages=semio-plugin-original-turn-output --lib --memory=3072 --output="$O" 🧰️framework > "$O/attempt.log" 2>&1
  code=$?; tail -15 "$O/attempt.log"
  if [ $code = 0 ] || grep -q "Compiling\|error\[E\|test result" "$O/attempt.log" "$O"/cargo.log 2>/dev/null; then echo "DONE code=$code"; exit $code; fi
  digest="$(grep -oE 'digest[ =:]+[0-9a-f]{64}' "$O/attempt.log" | grep -oE '[0-9a-f]{64}' | head -1)"; [ -z "$digest" ] || source="$digest"
  sleep 60
done
echo "error: no attempt reached Cargo"; exit 1
