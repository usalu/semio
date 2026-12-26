#!/bin/sh
# 🚚️ Publishes an already bundled and tested site into a folder without bundling again. Usage: publish.sh <build> <destination>
. "$(dirname "$0")/env.sh"
bun "$here/run-script.ts" '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site' 📜️script.ts publish --build "$1" --contribution '✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧬️schema/🔣️.json' --variants trinity-rewriting --destination "$2"
