#!/bin/zsh
# usage: retry.sh <list> <out.jsonl> <rounds>: repeats the offload for the files not yet run by a worker, sleeping between rounds
D="$(dirname "$0")"
for i in $(seq 1 "$3"); do
  "$D/run.sh" "$1" "$2" 1500 3 > /dev/null 2>&1
  python3 - "$1" "$2" <<'P' && exit 0
import json,sys
files=[l.strip() for l in open(sys.argv[1]) if l.strip()]
done={json.loads(l)["file"] for l in open(sys.argv[2]) if l.strip() and json.loads(l).get("kind")=="ran"}
sys.exit(0 if all(f in done for f in files) else 1)
P
  sleep 30
done
exit 1
