#!/bin/sh
# 🚪️ Opens one marked worker for compile units for 24 h with its two watchers, both apart from any chat, after a last look at every limit. The programs run from ~/.local/share/semio/rce-watch, outside the replicated tree: an edit of one was taken back there on 31 December. Usage, from the checkout root on the hub, only on the word of the coordinating session: sh open-with-both-watchers.sh <worker>
W=$1; T="$HOME/.local/share/semio/rce-watch"; R="$HOME/.local/share/semio/rce-logs/20261231"; L="$R/open-${W#g1-}.log"; E="$R/open-${W#g1-}.err"
[ -n "$W" ] || exit 2
pgrep -f "lend-for-units.py $W" && { echo "a watcher runs already"; exit 3; }
python3 -I - "$W" <<'P' || exit 4
import json, sys, time
base = f"/Users/Shared/semio-store/v1/origins/{sys.argv[1]}/"
load = lambda name: json.load(open(base + name, encoding="utf8"))
a, m, r, w = load("activity.json"), load("memory.json"), load("ready.json"), load("waiters.json")
d = next(row["store"] for row in load("partitions.json")["partitions"] if row["name"] == "d")
disk, age = m["host"]["swapVolumeFreeMegabytes"] / 1024, time.time() - min(a["wallMs"], m["atMs"]) / 1000
print(time.strftime("%T"), "round", round(a["turnMs"] / 1000), "left", a["total"] - a["done"], "disk", round(disk, 1), "available", m["host"]["availableMegabytes"], "swap", m["host"]["swapUsedMegabytes"], m["level"], "ready", r["state"], time.strftime("since %T", time.localtime(r["startedMs"] / 1000)), "waiting", w["count"], "d", d, "age", round(age))
sys.exit(0 if a["turnMs"] < 200000 and disk >= 15 and m["level"] == "calm" and m["host"]["swapUsedMegabytes"] < 6000 and r["state"] == "ready" and d["receipt"] == "readable" and (d["backing"] != "image" or d["mounted"]) and age < 300 else 1)
P
first=$(python3 -I "$T/start-apart.py" "$E" python3 -I "$T/lend-for-units.py" "$W" 24 12 240 "$L") || exit 5
second=$(python3 -I "$T/start-apart.py" "$E" python3 -I "$T/close-early.py" "$W" "$first" "$L" 200 6000) || { kill "$first"; exit 6; }
sleep 15; kill -0 "$first" && kill -0 "$second" && echo "watchers $first $second"; tail -n 2 "$L"
