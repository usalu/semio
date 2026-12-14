#!/bin/zsh
# 🗺️ Where a view of the pre-ticket file and of the catalog file differ from the body, to find what lowered an IoU: areas.sh <id> <scale> <view> [share] runs `where.ts` of the finish folder with a low share (default 0.2) on `$GEN/before/<id>.json` and on the catalog file and prints the clusters of both by size, largest first.
source "${0:A:h}/env.sh"
a="$1"; mkdir -p "$GEN/areas"
for w in before now; do
  f="$a"; [[ $w == before ]] && f="$GEN/before/$a.json"
  timeout 300 zsh "$A/run.sh" F:where.ts "$f" "$2" "$3" "${4:-0.2}" > "$GEN/areas/$a-$2-$3-$w.txt" 2>&1
  echo "## $w: $(head -1 "$GEN/areas/$a-$2-$3-$w.txt" | cut -c1-200)"
  python3 - "$GEN/areas/$a-$2-$3-$w.txt" <<'PY'
import re, sys
lines = open(sys.argv[1]).read().splitlines()
rows = []
for i, line in enumerate(lines):
    c = re.match(r"#(\d+) (\d+) cells, worst ([\d.]+) mm at \(([-\d.]+), ([-\d.]+)\) on the (\w+) boundary \((\d+) drawn, (\d+) volume", line)
    if c: rows.append((int(c[2]), f"   {c[2]} cells d{c[7]}/v{c[8]} worst {c[3]}mm @({c[4]},{c[5]}) | {'; '.join(lines[i + 1].split('shapes: ')[1].split('; ')[:3])} | {'; '.join(lines[i + 2].split('solids: ')[1].split('; ')[:3])}"))
for _, text in sorted(rows, reverse=True)[:8]: print(text[:330])
PY
done
