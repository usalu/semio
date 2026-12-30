#!/bin/zsh
# 📦️ Copies a verified site folder into the delivery checkout and checks every file against the site receipt. Never commits. Usage: deliver-site.sh <site folder> [<delivery folder>]
here=${0:A:h}; site=${1:?site folder}; to=${2:-$HOME/Documents/lowpoly.semio-tech.com}
bun=$(ls -t "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
[ -f "$site/index.html" ] && [ -f "$site/.semio-site.json" ] && [ -d "$to/.git" ] || { echo "site or delivery folder missing"; exit 2; }
[ -z "$(git -C "$to" status --porcelain)" ] || [ -n "${FORCE:-}" ] || { echo "the delivery folder has uncommitted changes; FORCE=1 replaces them"; git -C "$to" status --short | wc -l; exit 3; }
"$bun" "$here/lowpoly-check-pages.ts" "$site" || exit 4
/usr/bin/rsync -a --checksum --delete --exclude .git --exclude CNAME --exclude README.md "$site/" "$to/" || exit 5
"$bun" "$here/lowpoly-check-pages.ts" "$to" "$(cat "$to/CNAME")" || exit 6
echo "delivered $(shasum -a 256 "$to/.semio-site.json" | cut -c1-16), $(du -sh --exclude .git "$to" 2>/dev/null | cut -f1 || true) $(find "$to" -type f -not -path '*/.git/*' | wc -l) files, largest $(find "$to" -type f -not -path '*/.git/*' -exec stat -f %z {} + | sort -n | tail -1) bytes"
