#!/bin/zsh
# 🎫️ Closes the open REPAIR test-build tickets of one sweep workspace whose last check exited 0: close-proven.sh <ticket folder> <w index>.
cd /Users/ueli/Documents/semio || exit 2
ticket="$1"; index="$2"; out="$ticket/🗑️generated/sweep"; export SEMIO_LANGUAGE=en
last=$(/usr/bin/grep -E "^END w$index " "$out/status" | tail -1)
case "$last" in *" rc=0 "*) ;; *) echo "refused: w$index has no clean end: $last"; exit 1;; esac
round=$(echo "$last" | sed -E 's/.* r([0-9]+) .*/\1/'); manifest=$(/usr/bin/grep -E "^START w$index r$round " "$out/status" | tail -1 | sed -E 's/^START w[0-9]+ r[0-9]+ [0-9:]+ [0-9]+ crates //')
run=$(tail -5 "$out/w$index-r$round.txt" | /usr/bin/grep -aoE 'Run [0-9TZ]+-[0-9]+-[a-z0-9]+ ended with exit code 0' | tail -1 | cut -d' ' -f2)
[ -n "$run" ] || { echo "refused: no run record with exit code 0"; exit 1; }
awk -F'\t' -v w="$manifest" '$3==w{print $1"\t"$2"\t"$4"\t"$5}' "$ticket/🗑️generated/rpa/crates.tsv" | while IFS=$'\t' read -r id name kind package; do
 [ "$kind" = tests ] || { echo "left open ($kind): $id"; continue; }
 repo ticket show "$id" 2>/dev/null < /dev/null | /usr/bin/grep -q '`CLOSED`' && { echo "already closed: $id"; continue; }
 repo ticket close "$id" "\`$name\` compiles its tests again: \`repo cargo --store=shared --configuration=prototype -- check --manifest-path $manifest --tests --keep-going\` including this crate exited 0 on g1-server on $(date +%F) (run $run). Compile proof only." "$package" > /dev/null 2>&1 < /dev/null && echo "closed: $id" || echo "FAILED: $id"
done
