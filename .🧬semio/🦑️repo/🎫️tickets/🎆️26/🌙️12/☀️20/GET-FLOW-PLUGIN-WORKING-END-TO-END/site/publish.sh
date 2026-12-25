#!/bin/bash
# 📤️ Replaces the Pages checkout with a site folder that passes the check, keeping its `.git`: publish.sh <site folder> [checkout]. DRY=1 only lists the changes. Commits and pushes nothing.
set -eu -o pipefail
HERE=$(cd "$(dirname "$0")" && pwd -P)
out=$(cd "${1:?publish.sh <site folder> [checkout]}" && pwd -P)
target=$(cd "${2:-$HOME/Documents/flow.semio-tech.com}" && pwd -P)
[ -d "$target/.git" ] || { echo "error: $target is not a git checkout"; exit 2; }
case "$out/" in "$target/"*) echo "error: the site folder lies inside the checkout"; exit 2 ;; esac
case "$target/" in "$out/"*) echo "error: the checkout lies inside the site folder"; exit 2 ;; esac
host=$(python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]))["host"])' "$HERE/flow.json")
[ ! -f "$target/CNAME" ] || [ "$(tr -d '[:space:]' < "$target/CNAME")" = "$host" ] || { echo "error: $target belongs to another host"; exit 2; }
mail=$(git -C "$target" config user.email | cut -d@ -f1)
repo "$HERE/check.ts" "$out" --site "$HERE/flow.json" --forbid "$USER" ${mail:+--forbid "$mail"}
rsync -a --delete --itemize-changes ${DRY:+--dry-run} --exclude=/.git "$out/" "$target/"
[ -n "${DRY:-}" ] || echo "published into $target; review, commit and push it yourself"
