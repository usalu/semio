#!/bin/sh
# 🛟️ Ends as soon as the replica puts another local edit into .cache/f/lost, and prints which file it was.
cd /Users/ueli/Documents/semio || exit 1
before=$(ls .cache/f/lost | sort)
while :; do
  now=$(ls .cache/f/lost | sort); new=$(printf '%s\n%s\n' "$before" "$now" | sort | uniq -u)
  [ -n "$new" ] && { date; for d in $new; do python3 -c "import json,sys;j=json.load(open(sys.argv[1]));print(j['origin'],j['path'],sys.argv[1])" ".cache/f/lost/$d/.lost.json"; done; exit 0; }
  sleep 20
done
