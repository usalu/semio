#!/bin/sh
# 🚪️ The first trial on a machine that may hold work of its own: g1-m10, compile units, 24 h at most, word of the coordinating session, 31 December, about 04:56. Limits: disk 26 GiB, two rounds of 90 s, swap 3,000 MB, attestation 300 s, own requests waiting for 300 s, sandbox full, memory danger for 60 s. Run from the checkout root on the hub.
W=g1-m10; H="$HOME/.local/share/semio/rce-watch"; R="$HOME/.local/share/semio/rce-logs/20261231"; L="$R/open-m10.log"; E="$R/open-m10.err"
if pgrep -f "lend-for-units.py $W " >/dev/null; then echo "a watcher runs already"; exit 3; fi
python3 -I - <<'P' || exit 4
import json, sys, time
base = "/Users/Shared/semio-store/v1/origins/g1-m10/"
load = lambda name: json.load(open(base + name, encoding="utf8"))
a, m, r, w, t = load("activity.json"), load("memory.json"), load("ready.json"), load("waiters.json"), load("attest.json")
d = next(row["store"] for row in load("partitions.json")["partitions"] if row["name"] == "d")
disk, age = m["host"]["swapVolumeFreeMegabytes"] / 1024, time.time() - min(a["wallMs"], m["atMs"], t["wallMs"]) / 1000
fine = {"round": a["turnMs"] < 90000, "disk": disk >= 29, "memory": m["level"] == "calm", "swap": m["host"]["swapUsedMegabytes"] < 3000, "ready": r["state"] == "ready", "partition": d["receipt"] == "readable" and (d["backing"] != "image" or d["mounted"]), "records": age < 180, "nobody waits": w["count"] == 0, "backlog": t["queue"]["incoming"] < 300}
print(time.strftime("%T"), "round", round(a["turnMs"] / 1000), "left", a["total"] - a["done"], "disk", round(disk, 1), "available", m["host"]["availableMegabytes"], "swap", m["host"]["swapUsedMegabytes"], "incoming", t["queue"]["incoming"], "age", round(age), "not fine:", [name for name, value in fine.items() if not value])
sys.exit(0 if all(fine.values()) else 1)
P
python3 -I "$H/what-is-there.py" $W "$R/m10-before.json" >/dev/null || exit 5
first=$(python3 -I "$H/start-apart.py" "$E" python3 -I "$H/lend-for-units.py" $W 24 26 240 "$L") || exit 6
second=$(python3 -I "$H/start-apart.py" "$E" python3 -I "$H/close-early-2.py" $W "$first" "$L" rounds=90 swap=3000 attest=300 waiting=300 backlog=1000 sandbox=full) || { kill "$first"; exit 7; }
sleep 15; kill -0 "$first" && kill -0 "$second" && echo "watchers $first $second"; tail -n 2 "$L"
