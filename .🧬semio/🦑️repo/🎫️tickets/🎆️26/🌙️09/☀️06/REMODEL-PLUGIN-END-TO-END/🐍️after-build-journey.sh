#!/bin/sh
# 🧭️ After a component build: republishes the shard worker, runs the whole live journey against the served copy and prints one row per step. Usage (repo root): sh <this file>
export LC_ALL=en_US.UTF-8
ticket="$(cd "$(dirname "$0")" && pwd)"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
journey="$ticket/🧪️remodel-live-journey/📜️journey.mjs"
out="$ticket/🗑️generated/live-journey/after-build"
rm -rf "$out"
mkdir -p "$out"
"$bun" "$ticket/🧪️remodel-live-journey/📜️served-imports.mjs" > "$out/served-imports.log" 2>&1 || { cat "$out/served-imports.log"; exit 7; }
sh "$ticket/🐍️playground-restart.sh" || exit 3
trap 'sh "$ticket/🐍️playground-stop.sh"' EXIT
"$bun" "$journey" --steps boot --out "$out/boot" > "$out/boot.log" 2>&1 || { grep -E "^FAILED" "$out/boot.log"; exit 6; }
"$bun" "$journey" --steps import-quiet,import-large --out "$out/quiet" > "$out/quiet.log" 2>&1
"$bun" "$journey" --steps video --out "$out/video" > "$out/video.log" 2>&1
"$bun" "$journey" --steps import-toggle --out "$out/toggle" > "$out/toggle.log" 2>&1
"$bun" "$journey" --steps import --out "$out/import" > "$out/import.log" 2>&1
"$bun" "$journey" --steps run,results,model-window,undo-redo,export-mesh,document --panels tasks,tool-runs --out "$out/run" > "$out/run.log" 2>&1
"$bun" "$journey" --steps soak --soak-seconds 300 --out "$out/soak" > "$out/soak.log" 2>&1
"$bun" "$journey" --steps sizes,unusable,viewer,german --out "$out/rest" > "$out/rest.log" 2>&1
echo "journey done"
python3 -I - "$out" <<'E'
import json, os, sys
for group in ("quiet", "video", "toggle", "import", "run", "soak", "rest"):
    path = os.path.join(sys.argv[1], group, "report.json")
    if not os.path.exists(path):
        print(group, "NO REPORT")
        continue
    for step in json.load(open(path, encoding="utf8"))["steps"]:
        console = [row.get("text", "")[:220] for row in step.get("console", [])[:3]]
        print(step["id"], step.get("status"), str(step.get("reason", ""))[:220].replace("\n", " "), " || ".join(console) if step.get("status") != "passed" else "")
E
