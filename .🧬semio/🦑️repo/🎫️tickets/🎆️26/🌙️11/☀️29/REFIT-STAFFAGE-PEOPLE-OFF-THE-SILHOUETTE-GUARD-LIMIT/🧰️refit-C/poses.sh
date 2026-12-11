#!/bin/zsh
# 🤸️ The silhouette guard in every pose that is no key pose (`poses.ts` of the finish folder), for the people who draw a `body` shape and are therefore listed under `everyPose` of the fixture: poses.sh <id | file.json>… writes `$GEN/poses/<id>.txt` and prints the `POSES` line of each scale.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/poses"
for a in "$@"; do
  n="${${a:t}%.json}"; : > "$GEN/poses/$n.txt"
  for s in 50 100 200 500; do timeout 2400 zsh "$A/run.sh" F:poses.ts "$a" --scales $s >> "$GEN/poses/$n.txt" 2>&1; done
  grep "^POSES" "$GEN/poses/$n.txt" | cut -c1-220
done
