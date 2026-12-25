#!/bin/zsh
# 🔄️ Brings page sources (no Rust) that changed in the live tree since the last sync into the private copy ~/.lp/src, then lays the private overlay over them. Usage: lowpoly-page-sync.sh   Env: SINCE=<touch time, e.g. 202612240330>
here=${0:A:h}; live=${here%%/.🧬semio/*}; copy=$HOME/.lp/src; stamp=$HOME/.lp/page-sync.stamp
[ -n "${SINCE:-}" ] && touch -t "$SINCE" "$stamp"; [ -f "$stamp" ] || touch -t 202612240000 "$stamp"; touch "$stamp.next"; cd "$live" || exit 2
for part in 🧰️framework/🔨️modules 🧰️framework/🛍️products/💻️os ✏️s/🔌️plugins/💠️lowpoly ✏️s/🧑‍💻dev 🌎️hub/🧩️compositions/💠️lowpoly; do
  find "$part" \( -name node_modules -o -name target -o -name dist -o -name '🤖️generated' \) -prune -o -type f -cnewer "$stamp" \( -name '*.ts' -o -name '*.tsx' -o -name '*.css' -o -name '*.json' -o -name '*.mjs' \) -print &
done | tee "$HOME/.lp/page-sync.list" | /usr/bin/rsync -a --files-from=- ./ "$copy/"
wait; [ -d "$HOME/.lp/overlay" ] && /usr/bin/rsync -a "$HOME/.lp/overlay/" "$copy/"; mv "$stamp.next" "$stamp"; echo "synced $(wc -l < "$HOME/.lp/page-sync.list") files"
