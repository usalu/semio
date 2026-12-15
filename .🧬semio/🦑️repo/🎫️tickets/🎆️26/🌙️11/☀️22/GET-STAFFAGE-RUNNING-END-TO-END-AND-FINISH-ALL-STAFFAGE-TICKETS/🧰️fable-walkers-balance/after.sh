#!/bin/zsh
# 🔬️ The silhouette guard of landed people against the rows before (run it as a job of worker.sh): after.sh <asset id>… runs `measure.ts --poses` on the live file, keeps it as `$G/proof/<id>.silhouette.after.txt` and prints every row that went from PASS to FAIL against `<id>.silhouette.before.txt`, then one line per person with the live digest.
source "${0:A:h}/env.sh"; cd "$R"
for id in "$@"; do
  "$B" "$P" --poses $id > "$G/proof/$id.silhouette.after.txt" 2>&1
  python3 - "$G/proof/$id.silhouette.before.txt" "$G/proof/$id.silhouette.after.txt" "$id" "$(shasum -a 256 < "$C/👤️humans/$id/🔣️.json" | cut -c1-16)" <<'P' | tee -a "$G/proof/after.txt"
import sys
row = lambda path: {" ".join(l.split()[:3]): l.split()[-1] for l in open(path) if l.rstrip().endswith(("PASS", "FAIL"))}
b, a = row(sys.argv[1]), row(sys.argv[2])
worse = [k for k in a if a[k] == "FAIL" and b.get(k) == "PASS"]
for k in worse: print("PASS->FAIL", k)
print(f"{sys.argv[3]} live {sys.argv[4]} silhouette rows {len(a)} (before {len(b)}), PASS {sum(v == 'PASS' for v in a.values())} (before {sum(v == 'PASS' for v in b.values())}), PASS->FAIL {len(worse)}")
P
done
