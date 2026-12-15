#!/bin/zsh
# 🚶️ The whole way of one person (run it as a job of worker.sh): batch.sh <asset id> <clip[,clip…]> [<params json>] [<iterations>] keys the walk (key.sh), proves the candidate (prove.sh), lands it (land.sh) and compares the silhouettes (after.sh). It lands when check and validation hold and the gate holds; a gate that still fails lands only when every failing clip is another clip than the keyed ones and failed before as well (the gate of the file before is then run for the comparison), and the line says so. One summary line per step goes to `$G/batch.txt`.
source "${0:A:h}/env.sh"; cd "$R"
id="$1"
{
  zsh "$L/gate-instants.sh"
  zsh "$L/key.sh" "$id" "$2" "$3" "${4:-12}" | grep "rule failing\|^legs\|^drawings\|^anchor\|^keys\|^kept\|REFUSED\|rror" | tail -5 | cut -c1-300
  ok=0
  [[ -f "$KEEP/cand/$id.json" ]] || { echo "$id: no candidate (the gait was refused), not landed"; exit 0 }
  line="$(zsh "$L/prove.sh" "$id")"; echo "$line" | cut -c1-400
  if [[ "$line" == *"check 0 "* && "$line" == *"validate 0: VALID"* ]]; then
    if [[ "$line" == *"gate 0 "* ]]; then ok=1; else
      "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$KEEP/base/$id.json" --moments gate --no-progress > "$G/proof/$id.gate.before.txt" 2>&1
      python3 - "$G/proof/$id.gate.before.txt" "$G/proof/$id.gate.txt" "$2" <<'P' && ok=1
import re, sys
clips = lambda path: {m.group(1) for l in open(path) for m in [re.match(r"\s+clip (\S+)@", l)] if m} | {"pose:" + m.group(1) for l in open(path) for m in [re.match(r"\s+pose (\S+?):", l)] if m} | {l.strip()[:60] for l in open(path) if l.startswith("  ") and not re.match(r"\s+(clip|pose) ", l) and "authored" not in l and "unavailable" not in l}
before, after, keyed = clips(sys.argv[1]), clips(sys.argv[2]), set(sys.argv[3].split(","))
new = sorted(after - before | (after & keyed))
print(f"gate still fails for {sorted(after)}; failed before as well: {sorted(after & before)}; new or keyed: {new}")
sys.exit(1 if new else 0)
P
    fi
  fi
  if (( ok )); then zsh "$L/land.sh" "$id" && zsh "$L/after.sh" "$id"; else echo "$id: not landed"; fi
} 2>&1 | tee -a "$G/batch.txt"
