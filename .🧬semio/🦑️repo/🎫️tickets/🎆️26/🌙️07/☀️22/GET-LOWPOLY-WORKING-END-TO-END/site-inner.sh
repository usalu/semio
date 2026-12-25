#!/bin/zsh
# 📦️ Prepares the page, republishes the browser support files, bundles and publishes; site-run.sh starts it under a memory grant. Usage: site-inner.sh [<destination>]
here=${0:A:h}; cd "${here%%/.🧬semio/*}" || exit 2
FAST=1 PREPARE_ONLY=1 SUPPORT=1 zsh "$here/lowpoly-serve.sh" 2>&1 | cut -c1-400 | tail -12; [ ${pipestatus[1]} -eq 0 ] || exit 3
published=.cache/b/p/m/browser/prototype/modules; for part in 🧵️shard 🪞️vendor; do /usr/bin/rsync -a --delete "$published/$part/" "$HOME/.lp/src/$published/$part/"; done
zsh "$here/lowpoly-site.sh" "$@"
