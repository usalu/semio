#!/bin/bash
# 🧩️ The site for the interim module, in three steps. `site-int.sh series` (no Vite, seconds): the applied shell series, 55, 56, 57, 59 and 60 into
# 🗑️generated/series-int, applied on the capture and parsed; DIAG=1 adds the drop-site log patch 58 (on top of 57). `site-int.sh shell` (VITE, needs
# memory): bundles 🗑️generated/site-int with that series. `site-int.sh module [keep folder]` (no Vite, about a minute): grafts every
# procedural-new2 and flow-extension-{draw,brep,math}-new2 present in the keep folder into 🗑️generated/site-int-new; run it again as more
# arrive.
ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket" || exit 1
series="$ticket/🗑️generated/series-int" overlay="$HOME/.l/3f08/int-overlay"
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
case "${1:-}" in
  series)
    rm -rf "${series:?}"; mkdir -p "$series" || exit 1
    cp shell-release/*.patch shell-release-next/55-flow-pump-waits.patch shell-release-next/56-refused-turn-effects.patch shell-release-next/57-no-auto-cancel.patch shell-release-next/59-pick-without-label.patch shell-release-next/60-flow-host-recovery.patch "$series/" || exit 1
    [ "${DIAG:-}" != 1 ] || cp shell-release-next/58-effect-drop-log.patch "$series/" || exit 1
    "$bun" site-int-series.ts "$series" "$overlay" ;;
  shell)
    [ -d "$series" ] || { echo "run: site-int.sh series"; exit 1; }
    SITE_PATCHES="$series" SITE_FLOW_OVERLAY="$overlay" SITE_FLOW_SOURCE="${SITE_CAPTURE:-$HOME/.l/3f08/c/7bc6452f715a}" bash ./site-shell-only.sh site-int flow flow-extension-brep flow-extension-draw flow-extension-math procedural ;;
  module)
    keep="${2:-$HOME/.l/3f08/keep-modules-1227}" suffix="${SUFFIX:-new2}" stage=🗑️generated/int-modules
    [ -d 🗑️generated/site-int ] || { echo "run: site-int.sh shell"; exit 1; }
    rm -rf "${stage:?}"; mkdir -p "$stage" || exit 1
    folders=() taken=""
    for name in procedural flow-extension-draw flow-extension-brep flow-extension-math; do
      new="$keep/$name-$suffix"; [ -d "$new" ] || continue
      target=$(ls -d 🗑️generated/site-int/*-modules/*"️$name" 2>/dev/null | head -1); [ -n "$target" ] || { echo "site-int has no component $name"; exit 1; }
      folder=$(basename "$target") source="$new"; [ -d "$new/$folder" ] && source="$new/$folder"
      ls "$source"/*.core*.wasm >/dev/null 2>&1 || { echo "no core wasm yet in $source, left as it is"; continue; }
      ln -s "$source" "$stage/$folder" || exit 1; folders+=("$folder"); taken="$taken $name"
    done
    [ ${#folders[@]} -gt 0 ] || { echo "no *-$suffix module in $keep"; exit 1; }
    "$bun" graft-module.ts 🗑️generated/site-int 🗑️generated/site-int-new "$stage" "${folders[@]}" || exit 1
    for folder in "${folders[@]}"; do
      target=$(ls -d 🗑️generated/site-int-new/*-modules/"$folder" | head -1)
      if [ -f "$stage/$folder/🌉️bridge.js" ] && ! cmp -s "$stage/$folder/🌉️bridge.js" "$target/🌉️bridge.js"; then echo "bridge differs, taking the new one: $folder"; cp "$stage/$folder/🌉️bridge.js" "$target/"; fi
    done
    python3 -I fallback-seal.py 🗑️generated/site-int-new >/dev/null && echo "built 🗑️generated/site-int-new with new:$taken (the rest as site-int has it)" ;;
  *) echo "site-int.sh series | shell | module [keep folder]"; exit 2 ;;
esac
