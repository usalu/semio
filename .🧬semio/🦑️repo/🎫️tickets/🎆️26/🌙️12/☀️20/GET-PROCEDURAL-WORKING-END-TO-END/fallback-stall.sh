#!/bin/bash
# 🔎️ Traced single-drag runs on a fresh profile each, every console line kept: fallback-stall.sh <site> <2d|3d> <runs> <prefix>
cd "$(dirname "$0")" || exit 1; g=🗑️generated/graft
for i in $(seq 1 "$3"); do
  if [ "$2" = 2d ]; then drag="[110,483,128,483]"; first=35; else drag="[139,591,108,591]"; first=50; fi
  printf '{"steps":[{"goto":"http://127.0.0.1:6199/#/generation%s"},{"wait":%s},{"eval":"\\"MARK-DRAG\\""},{"drag":%s},{"wait":35},{"shot":"%s/%s-%s.png"},{"eval":"(document.body.innerText.match(/Computing [^\\\\n]*/)||[\\"settled\\"])[0]"}]}' "$2" "$first" "$drag" "$g" "$4" "$i" > "$g/$4-steps.json"
  ./fallback-boot.sh "$1" "$g/$4-steps.json" "$g/$4-$i.log"
  echo "$4-$i: $(grep -E '^[0-9.]+ eval' "$g/$4-$i.log" | tail -1 | cut -c1-80)"
done
