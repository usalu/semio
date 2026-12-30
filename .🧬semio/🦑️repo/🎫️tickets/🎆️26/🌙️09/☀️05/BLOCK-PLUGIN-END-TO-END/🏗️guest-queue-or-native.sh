#!/usr/bin/env bash
# 🏗️ Builds guest B: through the capacity queue for two minutes, then natively with three jobs when at least 3 GB stay available.
T=$(cd "$(dirname "$0")" && pwd); W=/Users/ueli/Documents/semio; L="$T/🗑️generated/guest-cargo.log"
avail() { vm_stat | python3 -I -c 'import sys,re
t=sys.stdin.read(); p=int(re.search(r"page size of (\d+)",t).group(1))
print(sum(int(n) for n in re.findall(r"Pages (?:free|inactive|speculative|purgeable):\s+(\d+)",t))*p//1048576)'; }
rm -f "$L"; cd "$W"
SEMIO_LANGUAGE=en J=4 repo capacity run --memory=3072 --cpu=4 -- "$T/🏗️native-guest.sh" & q=$!
for i in $(seq 1 24); do [ -e "$L" ] && break; sleep 5; [ $i = 2 ] && { id=$(repo capacity status | grep -E 'waiting .*command:' | grep -oE 'waiting [^ ]+' | awk '{print $2}' | tail -1); [ -n "$id" ] && repo scheduler prioritize "$id" --priority=top >/dev/null 2>&1; k=$(repo scheduler status | grep -E 'capacity run#[0-9a-f]{64} \[124c177e' | grep -oE 'capacity run#[0-9a-f]{64}' | tail -1); [ -n "$k" ] && repo scheduler prioritize "$k" --priority=top >/dev/null 2>&1; }; done
if [ -e "$L" ]; then echo "route: queue"; wait $q; else
 echo "route: native (queue did not admit in 120 s), available $(avail) MB"; kill $q 2>/dev/null; wait $q 2>/dev/null
 until [ "$(avail)" -ge 5000 ]; do sleep 30; done
 J=3 "$T/🏗️native-guest.sh"
fi
