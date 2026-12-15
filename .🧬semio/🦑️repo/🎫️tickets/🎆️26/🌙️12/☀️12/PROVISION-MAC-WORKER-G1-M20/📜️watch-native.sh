#!/bin/bash
set -uo pipefail
root=/Volumes/semio-store/v1/native/darwin-aarch64
out="$(cd "$(dirname "$0")" && pwd)/🗑️generated/native-rebaseline"
mkdir -p "$out"
deadline=$(( $(date +%s) + ${1:-3300} ))
while [ "$(date +%s)" -lt "$deadline" ]; do
  for d in $(ls "$root" | grep -E '^0[0-9]+-[0-9a-f]+$' | sort -r); do
    [ -e "$out/checked-$d" ] && continue
    cp "$root/$d/repo" "$out/repo-$d" && cp "$root/$d/native.json" "$out/native-$d.json" || continue
    sha=$(shasum -a 256 "$out/repo-$d" | cut -d' ' -f1)
    want=$(/Users/ueli/.local/bin/node -p 'JSON.parse(require("fs").readFileSync(process.argv[1],"utf8")).sha256' "$out/native-$d.json")
    n=$(strings "$out/repo-$d" | grep -c join.rebaseline)
    printf '%s %s sha=%s manifest=%s join.rebaseline=%s\n' "$(date +%H:%M:%S)" "$d" "$sha" "$want" "$n" | tee -a "$out/watch.log"
    touch "$out/checked-$d"
    if [ "$sha" = "$want" ] && [ "$n" -gt 0 ]; then echo "FOUND $d"; exit 0; fi
  done
  sleep 60
done
echo "TIMEOUT no binary with join.rebaseline"; exit 2
