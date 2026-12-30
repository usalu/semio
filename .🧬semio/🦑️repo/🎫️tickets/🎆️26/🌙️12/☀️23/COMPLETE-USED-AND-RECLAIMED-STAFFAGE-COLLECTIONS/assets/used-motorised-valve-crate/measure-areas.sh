#!/bin/zsh
# 📏️ Measures the 1:50 outer area of every thermal region with the validator and regenerates the candidate with them (areas.json).
HERE=${0:A:h}
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
python3 -c "import json;print(json.dumps({r:9.0 for r in ['pallet','crate','bedding','valve-bodies','actuators','hero-body','hero-actuator','stub-hot','stub-mixed','stub-cool']}))" > "$HERE/areas.json"
python3 "$HERE/author-used-motorised-valve-crate.py" > /dev/null
cd "$T" && python3 /private/tmp/K/slot.py $BUN r3-validate.ts --file "$HERE/🔣️.json" --rules thermal-coverage --no-print > /private/tmp/K/🗑️generated/used-motorised-valve-crate.areas.txt 2>&1
python3 - "$HERE" <<'PY'
import re, sys, json, pathlib
here = pathlib.Path(sys.argv[1])
text = pathlib.Path("/private/tmp/K/🗑️generated/used-motorised-valve-crate.areas.txt").read_text()
for scale in ("50", "100"):
    print("[DEBUG]", scale, {m.group(1): float(m.group(2)) for m in re.finditer(r'region "([^"]+)" at 1:' + scale + r' is ([0-9.]+) m', text)})
print("[DEBUG]", re.findall(r'all regions at (1:\d+) is ([0-9.]+)', text))
areas = {m.group(1): float(m.group(2)) for m in re.finditer(r'region "([^"]+)" at 1:50 is ([0-9.]+) m', text)}
(here / "areas.json").write_text(json.dumps(areas, indent=1) + "\n")
PY
python3 "$HERE/author-used-motorised-valve-crate.py"
