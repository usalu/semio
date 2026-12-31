#!/bin/sh
# 📦️ Copies an accepted Nest site into its Pages checkout. Usage: sh nest-deliver.sh STAGED_SITE PAGES_CHECKOUT
[ "$#" -eq 2 ] || { printf '%s\n' "Usage: $0 STAGED_SITE PAGES_CHECKOUT" >&2; exit 2; }
stage=$(CDPATH= cd -- "$1" && pwd -P) || exit 2
target=$(CDPATH= cd -- "$2" && pwd -P) || exit 2
case "$stage/" in "$target/"*) exit 2;; esac
case "$target/" in "$stage/"*) exit 2;; esac
[ -d "$target/.git" ] && [ ! -e "$stage/.git" ] || exit 2
for file in index.html 404.html 2d/index.html 3d/index.html '2d/🔌️plugin-modules/🪺️nest/🧾️receipt.json' '3d/🔌️plugin-modules/🪺️nest/🧾️receipt.json'; do
    [ -s "$stage/$file" ] || { printf '%s\n' "Missing release payload: $file" >&2; exit 2; }
done
[ -f "$stage/.nojekyll" ] && [ "$(cat "$stage/CNAME")" = nest.semio-tech.com ] || exit 2
rsync -ac --delay-updates --delete-after --exclude=/.git --exclude=/README.md "$stage/" "$target/" || exit $?
changes=$(rsync -acni --delete --exclude=/.git --exclude=/README.md "$stage/" "$target/") || exit $?
[ -z "$changes" ] || { printf '%s\n' "$changes"; exit 1; }
