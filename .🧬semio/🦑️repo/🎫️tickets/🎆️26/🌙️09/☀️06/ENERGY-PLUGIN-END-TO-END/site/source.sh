#!/bin/sh
# usage: source.sh — the interface source of the energy site: BIM's proven 1223e site source (app channel 26) cloned to ~/.frz/energy-site/src, with energy's folders from live and energy's shell patch. BIM's copy stays untouched.
set -e
here=$(cd "$(dirname "$0")" && pwd); live=${here%/.🧬semio/*}; copy="$HOME/.frz/energy-site/src"
[ -d "$copy" ] || { mkdir -p "$(dirname "$copy")"; cp -Rc "$HOME/.frz/site-1223e/src" "$copy"; }
for folder in "✏️s/🔌️plugins/🔋️energy" "🌎️hub/🧩️compositions/🔋️energy"; do
  mkdir -p "$copy/$folder"; rsync -a --delete --exclude='*.rs' --exclude='Cargo.*' --exclude='target/' --exclude='.cache/' --exclude='node_modules' "$live/$folder/" "$copy/$folder/"
done
patch="$here/../energy-site-shell.patch"
if (cd "$copy" && patch -p1 -R -F0 -f --dry-run <"$patch" >/dev/null); then echo "[site] shell patch already applied"; else (cd "$copy" && patch -p1 -F2 -f --no-backup-if-mismatch <"$patch"); fi
echo "[site] source in $copy"
