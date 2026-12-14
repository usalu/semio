#!/usr/bin/env bash
# 🛬️ Lands a lane's landing/ folder onto the live catalog when the live file still equals the lane's before/ version (or is already the landed one): land.sh <lane>
set -u
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
T="$(cd "$(dirname "$0")/.." && pwd)"; L="$T/🧰️$1"; C="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
cd "$L/landing" && find . -type f | while read -r f; do r="${f#./}"; live="$OLDPWD/$C/$r"
  if cmp -s "$f" "$live"; then echo "same $r"
  elif [ ! -f "$L/before/$r" ] || cmp -s "$L/before/$r" "$live"; then cp "$f" "$live.land.tmp" && mv "$live.land.tmp" "$live" && echo "landed $r"
  else echo "CONFLICT $r (live differs from before)"; fi; done
