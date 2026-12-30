#!/bin/zsh
# 📏️ Measures the outer area of every thermal region with the validator (probe areas of 9 m² make every region report) and prints them per scale.
HERE=${0:A:h}
T=${HERE:h:h:h:h:h}/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
mkdir -p "$HERE/🗑️generated"
python3 -c "import json;print(json.dumps({r:9.0 for r in ['soundboard','worn-soundboard','frame','back','bridges','strings','pins','handle','hammers','stand-frame','stand-straps']}))" > "$HERE/🗑️generated/probe.json"
python3 "$HERE/author-used-hammered-dulcimer.py" "$HERE/🗑️generated/probe.json" > /dev/null
cd "$T" && python3 "$HERE/../../slot.py" $BUN r3-validate.ts --file "$HERE/🔣️.json" --rules thermal-coverage --no-print > "$HERE/🗑️generated/areas.txt" 2>&1
python3 - "$HERE" <<'PY'
import re, sys, pathlib
text = (pathlib.Path(sys.argv[1]) / "🗑️generated" / "areas.txt").read_text()
for scale in ("50", "100", "200", "500"):
    print("[DEBUG]", scale, {m.group(1): float(m.group(2)) for m in re.finditer(r'region "([^"]+)" at 1:' + scale + r' is ([0-9.]+) m', text)})
print("[DEBUG]", re.findall(r'all regions at (1:\d+) is ([0-9.]+)', text))
PY
python3 "$HERE/author-used-hammered-dulcimer.py" "$HERE/areas.json"
