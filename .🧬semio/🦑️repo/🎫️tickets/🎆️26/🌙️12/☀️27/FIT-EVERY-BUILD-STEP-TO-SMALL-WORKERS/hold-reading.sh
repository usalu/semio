#!/bin/zsh
# 🔎️ After the landing of the hold stage: the hub's own answer, then what three held workers write about native work since then. Reads only.
T="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; O="$T/🗑️generated/hold-reading"; mkdir -p "$O"; cd "$HOME/Documents/semio"
X="$HOME/.local/share/semio/native-build-asks-the-hold-stage"
logs() { for m in g1-m08 g1-m03 g1-m17; do timeout 60 repo fleet mesh call $m log --json --language=en > "$O/$m-$1.json" 2>/dev/null & done; wait; }
until [ "$(date +%H%M)" -ge 0025 ] && [ "$(date +%H%M)" -lt 0600 ]; do sleep 10; done; logs before
until [ "$(date +%H%M)" -ge 0033 ]; do sleep 5; done
python3 -I - "$X" <<'P'
import hashlib, json, os, sys
x = sys.argv[1]; live = os.path.expanduser("~/Documents/semio/"); h = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.exists(p) else None
rows = [(f, h(live + f) == h(x + "/tree/" + f)) for f in json.load(open(x + "/stage.json"))["bases"]]
print(sum(ok for _, ok in rows), "of", len(rows), "files on live are the landed text"); [print("  NOT:", f[-90:]) for f, ok in rows if not ok]
P
echo "== reading on the hub, $(date +%H:%M:%S)"; node "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/📤️publication/⌨️command/🟦️.ts" "$HOME/Documents/semio"; echo "exit $?"
sleep 420; logs after; echo "logs taken $(date +%H:%M:%S)"
