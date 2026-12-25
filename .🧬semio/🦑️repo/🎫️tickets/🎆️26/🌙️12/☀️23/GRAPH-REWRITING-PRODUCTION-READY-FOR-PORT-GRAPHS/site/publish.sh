#!/bin/sh
# 🚀️ Optimizes the built component, bundles and publishes the site, then checks the published folder. Usage: publish.sh <pages folder>
. "$(dirname "$0")/env.sh"
[ -d "$1/.git" ] || { echo "publish.sh <pages folder with its .git>"; exit 1; }
mkdir -p "$here/../🗑️generated/site"; sh "$here/materialize.sh" || exit 1
sh "$here/refresh.sh" component
python3 -I "$here/heal.py" "$here/../🗑️generated/site/heal.log" "$1" || exit 1
"$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" "$here/check-site.ts" "$1"
