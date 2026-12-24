#!/bin/sh
# 🛟️ Plan B playground for BIM on 127.0.0.1:6320: a private copy of the frozen snapshot and the materialized component under ~/.frz/planb; kept documents go to ~/.frz/planb/data.
# usage: [REACT=development|production] [PORT=6320] sh planb-serve.sh [--module]  (REACT picks React's build: development, the default, for tests of behaviour, production for every speed number; --module transpiles ~/.frz/bim-component-1223b again)
set -e
here=$(cd "$(dirname "$0")" && pwd)
live=${here%/.🧬semio/*}
root="$HOME/.frz/planb/src"
bun=$(ls "$live"/.cache/b/t/m/bun/*/bun | head -1)
cd "$root"
if [ "$1" = "--module" ] || [ ! -f "$root/.cache/b/p/m/browser/prototype/modules/🏬️bim/🌉️bridge.js" ]; then "$bun" "$here/planb/module.mjs"; fi
cd "$live"
exec repo capacity run --memory=768 -- repo tools exec --light --cwd="$root" bun -- "$here/planb/serve.mjs" "$root" "${PORT:-6320}" "${REACT:-development}"
