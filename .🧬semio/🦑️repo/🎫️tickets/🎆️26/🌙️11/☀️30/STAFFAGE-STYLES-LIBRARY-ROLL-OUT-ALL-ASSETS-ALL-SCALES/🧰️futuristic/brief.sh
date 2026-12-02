#!/bin/sh
# 🔎️ Worker c: compact modelling brief of one asset (frames, 1:50 solids, coarse extents, poses): sh brief.sh <category/slug>
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
"$BUN" ./🔎️inspect-c.ts "$1" --frames --solids 50 | awk '
/^=====/ {print substr($0,1,200); next}
/^default pose/ {next}
/ p .* L / {printf "%s<%s L%s o %s %s %s u %s %s %s v %s %s %s w %s %s %s\n",$1,$3,$5,$7,$8,$9,$11,$12,$13,$15,$16,$17,$19,$20,$21; next}
/^   solid/ {printf "  %s|%s|%s|%s %s %s %s %s %s %s\n",$2,$3,$4,$5,$8,$9,$10,$11,$12,$13; next}
/^scale/ {print substr($0,1,140); s=$2; next}
/^   2D/ {print; next}
s!="50" && s!="100" {printf "   %s %s: %s %s %s .. %s %s %s\n",$1,$2,$5,$6,$7,$9,$10,$11}'
python3 - "$1" <<'PY'
import json,sys
a=json.load(open(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/{sys.argv[1]}/🔣️.json"))["asset"]
for p in a["poses"]: print("pose",p["id"], json.dumps(p.get("bones")).replace('"angleDeg"','a').replace('"abductionDeg"','ab').replace('"twistDeg"','tw'), p.get("root") or "")
print("clips",[(c["id"],c["durationS"]) for c in a["clips"]])
for k in ("50","100","200","500"):
    r=a["representations"][k]; print(k, "rep bones", sorted({s["bone"] for v in r["geometry"].values() for s in v}))
PY
