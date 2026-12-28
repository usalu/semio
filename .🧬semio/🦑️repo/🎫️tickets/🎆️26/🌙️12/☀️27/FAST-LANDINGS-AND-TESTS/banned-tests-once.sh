# 🧯 Runs the four banned tests once, one at a time, and stops at the first change of live's stores. Usage: bash banned-tests-once.sh <witness script>
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; unset SEMIO_CAS_ROOT SEMIO_MACHINE_STATE_DIRECTORY SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT
cd /Users/ueli/Documents/semio || exit 9
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; G="$T/🗑️generated/banned"; mkdir -p "$G"; L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'; n=0
for f in "$L/🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts" "$L/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts" "$L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-independent-fit.test.ts" "$L/🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts"; do
 n=$((n+1)); python3 -I "$1" "$G/a$n.json" && python3 -I "$T/live-stores.py" save "$G/s$n.json" || exit 9
 grep -q '"p m names"' "$G/a$n.json" && ! grep -q '"names of b": "' "$G/a$n.json" || { echo "EMPTY RECORD"; exit 9; }
 echo "== $n ${f##*library/} $(date +%H:%M:%S)"; repo stage test "$HOME/.local/share/semio/graph-fixture-stage" --language=en -- "$f"; echo "test $n exit $? $(date +%H:%M:%S)"
 python3 -I "$1" "$G/b$n.json"; w=$(python3 -I "$1" "$G/a$n.json" "$G/b$n.json"); echo "$w"; python3 -I "$T/live-stores.py" compare "$G/s$n.json"; s=$?
 case "$w" in *unchanged*) ;; *) echo "STOPPED after test $n: witness"; exit 3;; esac; [ $s = 0 ] || { echo "STOPPED after test $n: stores"; exit 3; }
done
echo "all four done"
