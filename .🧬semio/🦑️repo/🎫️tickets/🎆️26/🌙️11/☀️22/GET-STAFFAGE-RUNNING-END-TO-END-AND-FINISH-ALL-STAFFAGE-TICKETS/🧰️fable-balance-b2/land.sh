#!/bin/zsh
# 🛬️ The write of the trial copy of `traveller.sh`: land.sh refuses unless every proof beside the copy is clean (guard OK, 0 `validateAsset` issues, 0 sweep findings, largest share within 75 %, 0 hard findings of the gate, the four balance grids clean, check CLI ✓, no pose row that passed before fails now) and the catalog file still has the digest the copy was made from; then it writes the copy over the catalog file (the file as it was goes to `🗑️generated/fable-balance-b2/before/<id>.json`).
K="${0:A:h}"; G="${K:h}/🗑️generated/fable-balance-b2"; a=traveller-with-rolling-suitcase; t="$G/trial/$a.json"
f="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/$a/🔣️.json"
no() { echo "$a: $1, nothing written"; exit 1; }
[[ -s "$t" ]] || no "no trial copy"
for p in guard exact gate poses scan check; do [[ "$G/$a-$p-trial.txt" -nt "$t" ]] || no "the $p proof is older than the copy"; done
grep -q "silhouette: OK" "$G/$a-guard-trial.txt" && grep -q "validate: 0 issues" "$G/$a-guard-trial.txt" && grep -q "three-views sweep: 0 findings" "$G/$a-guard-trial.txt" || no "guard, validateAsset or sweep not clean"
tail -1 "$G/$a-exact-trial.txt" | grep -q "WITHIN$" || no "a distance check is above 75 %"
grep -q "^hard findings: 0" "$G/$a-gate-trial.txt" || no "gate not clean"
[[ "$(grep -c " clean$" "$G/$a-scan-trial.txt")" == 4 ]] || no "a balance grid is not clean"
sed -E "s/\x1b\[[0-9;]*m//g" "$G/$a-check-trial.txt" | grep -q "^✓" || no "the check CLI fails on the copy"
python3 - "$G/$a-poses-before.txt" "$G/$a-poses-trial.txt" <<'PY' || no "a pose row that passed before fails now"
import re, sys
def rows(path):
    return {m.group(1): line.split()[-1] for line in open(path) if (m := re.match(r"\S+ (1:\d+ \S+) feature", line))}
before, now = rows(sys.argv[1]), rows(sys.argv[2])
sys.exit(1 if len(before) != len(now) or any(before[k] == "PASS" and now.get(k) != "PASS" for k in before) else 0)
PY
now="$(shasum -a 256 < "$f" | cut -c1-16)"; [[ "$now" == "$(cat "$t.base")" ]] || no "the catalog file changed since the copy was made"
mkdir -p "$G/before"; cat "$f" > "$G/before/$a.json"
cat "$t" > "$f"; echo "$a: written $now -> $(shasum -a 256 < "$f" | cut -c1-16), $(wc -c < "$f" | tr -d ' ') bytes, $(date +%F\ %H:%M)"
