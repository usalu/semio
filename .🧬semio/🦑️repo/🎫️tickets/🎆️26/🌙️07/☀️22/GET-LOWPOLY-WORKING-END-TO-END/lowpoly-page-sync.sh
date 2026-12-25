#!/bin/zsh
# 🔄️ Brings every page source (no Rust) that differs between the live tree and the private copy ~/.lp/src into the copy, then lays the private overlay over it. Usage: lowpoly-page-sync.sh
here=${0:A:h}; live=${here%%/.🧬semio/*}; copy=$HOME/.lp/src; cd "$live" || exit 2; : > "$HOME/.lp/page-sync.list"
for part in 🧰️framework ✏️s/🔌️plugins/💠️lowpoly ✏️s/🧑‍💻dev 🌎️hub/🧩️compositions/💠️lowpoly; do
  mkdir -p "$copy/$part"
  /usr/bin/rsync -a -u -i --exclude node_modules --exclude target --exclude dist --exclude '🤖️generated' --include '*/' --include '*.ts' --include '*.tsx' --include '*.css' --include '*.json' --include '*.mjs' --include '*.js' --include '*.svg' --include '*.html' --exclude '*' --prune-empty-dirs "$part/" "$copy/$part/" >> "$HOME/.lp/page-sync.list" || exit 3
done
[ -d "$HOME/.lp/overlay" ] && /usr/bin/rsync -a -u "$HOME/.lp/overlay/" "$copy/"; echo "synced $(grep -c '^>f' "$HOME/.lp/page-sync.list") files"
