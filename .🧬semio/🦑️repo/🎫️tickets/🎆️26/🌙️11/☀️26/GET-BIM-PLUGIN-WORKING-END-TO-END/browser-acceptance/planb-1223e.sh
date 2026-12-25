#!/bin/sh
# 🧫️ The test copy for a new component: plan B's dependencies and caches, the plugins (and hub descriptor) from the snapshot the component was built from, the framework from the live tree, so every shell fix is in.
# usage from the repository root: sh <this file> <component.wasm>   (SNAPSHOT overrides the build root)
# If the live shell does not boot against the component, fall back to PLANB_SRC=$HOME/.frz/planb/src and say so: live has moved past the component's sources.
set -e
here=$(cd "$(dirname "$0")" && pwd); ticket=$(dirname "$here"); live=${ticket%/.🧬semio/*}; copy="$HOME/.frz/planb-1223e"
snapshot=${SNAPSHOT:-$HOME/.l/3f08/c/d86e745d9b92}
[ -d "$snapshot/✏️s" ] || { echo "no snapshot at $snapshot" >&2; exit 4; }
[ -f "$1" ] || { echo "usage: sh planb-1223e.sh <component.wasm>" >&2; exit 2; }
[ ! -e "$copy" ] || { echo "$copy exists: look at it and remove it first" >&2; exit 3; }
cp -Rc "$HOME/.frz/planb" "$copy"; rm -rf "$copy/data"
overlay() { # <source root> <tree>
  find "$1/$2" -type f \( -name '*.ts' -o -name '*.tsx' -o -name '*.css' -o -name '*.json' \) -not -path '*/node_modules/*' -not -path '*/.cache/*' -not -path '*/target/*' | while IFS= read -r file; do
    out="$copy/src/${file#"$1"/}"; mkdir -p "$(dirname "$out")"; cp -c -f "$file" "$out"
  done
}
overlay "$live" "🧰️framework"
rm -rf "$copy/src/✏️s"; overlay "$snapshot" "✏️s"; overlay "$snapshot" "🌎️hub"
# The only known contract difference: the component may send `revealed` / `revealedRow` on a tree window, which live's strict decoder refuses until the merge of 1223e is in.
python3 -I - "$copy/src/🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/📦️wire/🧾️typed/🟦️.ts" "$snapshot/🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/📦️wire/🧾️typed/🟦️.ts" <<'PY'
import re, sys
copy, snap = (open(path, encoding="utf-8").read() for path in sys.argv[1:])
line = lambda text: re.search(r"(?m)^.*\*treeWindow\(value: unknown\).*$", text)[0]
if "revealedRow" not in line(copy):
    open(sys.argv[1], "w", encoding="utf-8").write(copy.replace(line(copy), line(snap)))
    print("tree window decoder taken from the snapshot")
PY
PLANB_SRC="$copy/src" BIM_DESCRIPTOR_ROOT="$copy/src" BIM_COMPONENT="$1" repo tools exec --light --cwd="$copy/src" bun -- "$ticket/planb/module.mjs"
python3 -I "$ticket/guest-recovery-1223/materialized.py" "$copy/src"
echo "PLANB_SRC=$copy/src"
