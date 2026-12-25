#!/bin/sh
# 🧬️ Merges the equal functions of the transpiled component core in place, after the law of the tool holds. usage: merge-core.sh SITE_SRC MAP_OUT
set -e
src=${1:?site source} map=${2:?map output}; here=$(cd "$(dirname "$0")" && pwd); bun=$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
tool="$HOME/.frz/bim-merge/merge-functions"
[ "$tool" -nt "$here/merge-functions.rs" ] || { mkdir -p "$(dirname "$tool")"; rustc --edition 2021 -C opt-level=3 -o "$tool" "$here/merge-functions.rs"; }
(cd "$here" && MERGE_FUNCTIONS="$tool" "$bun" test ./merge-functions.test.ts)
core="$src/.cache/b/p/m/browser/prototype/modules/🏬️bim/semio_hub_bim_component.core.wasm"
"$tool" "$core" "$core.merged" "$map"
"$bun" --smol -e 'if (!WebAssembly.validate(await Bun.file(process.argv[1]).arrayBuffer())) process.exit(1)' "$core.merged" || { echo "the merged core is not valid" >&2; exit 7; }
chmod u+w "$core"; mv -f "$core.merged" "$core"
