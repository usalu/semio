#!/bin/sh
# 🧫️ The test copy for a new component: plan B's dependencies and caches, the plugins (and hub descriptor) from the snapshot the component was built from, the framework from the live tree, so every shell fix is in.
# usage: SNAPSHOT=<build root> SITE_NAME=<folder below ~/.frz> SITE_PATCHES="<patches>" sh site/source.sh — the component follows with site/component.sh
# If the live shell does not boot against the component, fall back to PLANB_SRC=$HOME/.frz/planb/src and say so: live has moved past the component's sources.
set -e
here=$(cd "$(dirname "$0")" && pwd); ticket=$(dirname "$here"); live=${ticket%/.🧬semio/*}; copy="$HOME/.frz/${SITE_NAME:-site-1223e}"
snapshot=${SNAPSHOT:-$HOME/.l/3f08/c/d86e745d9b92}
[ -d "$snapshot/✏️s" ] || { echo "no snapshot at $snapshot" >&2; exit 4; }
[ ! -e "$copy" ] || { echo "$copy exists: look at it and remove it first" >&2; exit 3; }
cp -Rc "$HOME/.frz/planb" "$copy"; rm -rf "$copy/data"
overlay() { # <source root> <tree>
  find "$1/$2" -type f \( -name '*.ts' -o -name '*.tsx' -o -name '*.css' -o -name '*.json' \) -not -path '*/node_modules/*' -not -path '*/.cache/*' -not -path '*/target/*' | while IFS= read -r file; do
    out="$copy/src/${file#"$1"/}"; mkdir -p "$(dirname "$out")"; cp -c -f "$file" "$out"
  done
}
framework=${FRAMEWORK_ROOT:-$live}
[ -d "$framework/🧰️framework" ] || { echo "no framework at $framework" >&2; exit 4; }
overlay "$framework" "🧰️framework"; echo "framework from $framework"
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
for patch in ${SITE_PATCHES:-}; do (cd "$copy/src" && patch -p1 -F0 -s --no-backup-if-mismatch <"$patch") || { echo "does not apply: $patch" >&2; exit 5; }; echo "applied $(basename "$patch")"; done
find "$copy/src" \( -name node_modules -prune \) -o -type f ! -perm -u+w -print0 | xargs -0 chmod u+w
echo "SITE_SRC=$copy/src"
