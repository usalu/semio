#!/bin/sh
# 📦️ Copies the assembled site into the delivery checkout; `.git` and `README.md` stay. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
target="$HOME/Documents/nest.semio-tech.com"
[ -f "$ticket/🗑️generated/site/index.html" ] && [ -d "$target/.git" ] || exit 2
rsync -a --delete --exclude=/.git --exclude=/README.md "$ticket/🗑️generated/site/" "$target/" && diff -rq "$ticket/🗑️generated/site" "$target"
