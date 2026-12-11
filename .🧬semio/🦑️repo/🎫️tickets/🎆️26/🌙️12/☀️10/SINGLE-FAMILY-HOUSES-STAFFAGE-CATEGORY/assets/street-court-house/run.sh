#!/bin/zsh
# Runs one heavy command under the host capacity gate and returns when the command itself has ended, even when the gate wrapper lingers afterwards: usage `MEM=2048 run.sh <command> <args…>`; prints the command's output without the gate's progress lines and exits with the command's code.
H="${0:A:h}"
mkdir -p "$H/🗑️generated"
done_file="$H/🗑️generated/.run-$$-$RANDOM"
out_file="$done_file.out"
repo --language=en capacity run --memory=${MEM:-2048} -- /bin/zsh -c '"$@"; echo $? > "$0"' "$done_file" "$@" > "$out_file" 2>&1 &
gate=$!
while [[ ! -f "$done_file" ]] && kill -0 $gate 2>/dev/null; do sleep 2; done
n=0
while kill -0 $gate 2>/dev/null && (( n < 5 )); do sleep 2; n=$((n + 1)); done
tree() { for c in $(pgrep -P $1); do tree $c; done; echo $1; }
if kill -0 $gate 2>/dev/null; then kill $(tree $gate) 2>/dev/null; fi
grep -v '^\[capacity\]\|^Run \|^\[implementation\]\|^Queued\|\[warden\]' "$out_file"
code=$(cat "$done_file" 2>/dev/null || echo 143)
rm -f "$done_file" "$out_file"
exit $code
