#!/bin/bash
# 🧪️ Slider cases on grafted sites: graft-test.sh <one|rapid|early> <site>... ; each site folder named site-new-<variant> writes 🗑️generated/graft/core-<variant>-<editor>-<kind>.jsonl
cd "$(dirname "$0")" || exit 1
kind=$1; shift
for editor in 2d 3d; do for site in "$@"; do
  out=🗑️generated/graft/core-${site##*-}-$editor-$kind.jsonl; rm -f "$out"
  ./fallback-cases.sh "$site" $editor "$kind" 5 "$out" >/dev/null
  echo "${site##*-} $editor $kind: $(python3 -I -c 'import json,sys;r=[json.loads(l) for l in open(sys.argv[1])];a=[x.get("after") or {} for x in r];print(f"runs={len(r)} drawn={sum(bool(i.get(\"drawn\")) for i in a)} clean={sum(bool(i.get(\"ok\")) for i in a)} notice={sum(1 for i in a if i.get(\"notices\"))} driver-error={sum(\"error\" in x for x in r)}")' "$out")" | tee -a 🗑️generated/graft/core-summary.txt
done; done
