#!/bin/sh
# 📻 Retro build: rest frames, the hand-set renditions, validation, then every listed pose through the real pipeline (evaluate with the styling, depict, writeSvg) and one proof PNG per asset and pose under 🗑️generated/retro-real.
set -e
cd "$(dirname "$0")"
mkdir -p "🗑️generated"
node --experimental-transform-types --no-warnings "🧰️retro-rings.ts" rest "🗑️generated/retro-rest.json"
python3 "🧰️retro-author.py"
node --experimental-transform-types --no-warnings "🧰️retro-validate.ts"
BUN="$(ls ../../../../../../../.cache/b/t/m/bun/*/bun | head -1)"
"$BUN" "🧰️retro-render.ts"
uv run --quiet --no-project --with resvg-py --with pillow python "🧰️retro-proof.py"
