# 📸 Runs custody and fleet-status once from a snapshot of the hub (`repo test-file`, the way of the accident of 26 December), one at a time, stops at the first change of live's stores. Only on the main session's word. Usage: bash banned-tests-snapshot.sh <witness script> [number of the first test, 2 = only fleet-status]
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_TEST_FILE_OFFLOAD=never; unset SEMIO_CAS_ROOT SEMIO_MACHINE_STATE_DIRECTORY SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT
cd /Users/ueli/Documents/semio || exit 9
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; G="$T/🗑️generated/banned-snapshot"; mkdir -p "$G"; L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'; n=0
index_files() { find "$PWD/.cache/b/p/m" -type f 2>/dev/null | wc -l | tr -d ' '; }
free=$(df -g "$PWD" | awk 'NR==2{print $4}'); echo "free: $free GiB"; [ "$free" -ge 35 ] || { echo "NOT STARTED: less than 35 GiB free, a reclaim could run"; exit 9; }
grep -q '"o"' "$1" || { echo "NOT STARTED: the witness does not cover partition o yet"; exit 9; }
NET="$HOME/.local/share/semio/store-net-$(date +%Y%m%dT%H%M%S)"; mkdir -p "$NET"
for x in p d o r; do mkdir -p "$NET/$x"; ls -la "$PWD/.cache/b/$x" > "$NET/$x.names.txt" 2>&1; find "$PWD/.cache/b/$x" -maxdepth 1 -type f -size -1024k -exec cp -cp {} "$NET/$x/" \; ; done; ls -la "$PWD/.cache/b" > "$NET/b.names.txt"
echo "net: $NET, $(find "$NET" -type f | wc -l | tr -d ' ') files"; for x in p d o r; do for g in "$NET/$x"/*; do [ -f "$g" ] && { cmp -s "$g" "$PWD/.cache/b/$x/$(basename "$g")" || { echo "NET DIFFERS $g"; exit 9; }; }; done; done
for f in "$L/🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts" "$L/🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts"; do
 n=$((n+1)); [ "$n" -ge "${2:-1}" ] || continue; python3 -I "$1" "$G/a$n.json" && python3 -I "$T/live-stores.py" save "$G/s$n.json" || exit 9
 grep -q '"p m names"' "$G/a$n.json" && ! grep -q '"names of b": "' "$G/a$n.json" || { echo "EMPTY RECORD"; exit 9; }
 before=$(index_files); [ "$before" -gt 1000 ] || { echo "NO INDEX COUNT"; exit 9; }
 echo "== $n ${f##*library/} $(date +%H:%M:%S)"; o="$G/run$n.log"; repo test-file --language=en -- "$f" > "$o" 2>&1; c=$?; cat "$o"; echo "test $n exit $c $(date +%H:%M:%S)"
 signs=$(grep -nE "^\[test-file\].*( ran on |another machine|remote run was not used|another worker|remote execution required)" "$o" | head -3); [ -z "$signs" ] || { echo "$signs"; echo "STOPPED after test $n: signs of a hand-over to a worker"; exit 3; }
 after=$(index_files); echo "index files: $before -> $after"; [ $((before-after)) -le 300 ] || { echo "STOPPED after test $n: index lost files"; exit 3; }
 python3 -I "$1" "$G/b$n.json"; w=$(python3 -I "$1" "$G/a$n.json" "$G/b$n.json"); echo "$w"; python3 -I "$T/live-stores.py" compare "$G/s$n.json"; s=$?
 case "$w" in *unchanged*) ;; *) echo "STOPPED after test $n: witness"; exit 3;; esac; [ $s = 0 ] || { echo "STOPPED after test $n: stores"; exit 3; }
done
echo "both done"
