#!/bin/bash
# 🌱️ Grafts every module found in ~/.l/3f08/keep-modules-1227/*-new (KEEP overrides) into site-trial-release:
# site-7bc[-<extra names>]-a (patches 43 and 47 as bundle edits) and -b (plus patches 40-42). procedural-new alone gives site-7bc-a/-b;
# run it again when brep-new (or math-new, draw-new) arrives. Without --now it first waits for the PACKAGED line and procedural-new.
# A *-new folder is either the module folder itself or a modules root holding it. graft-new-core.sh [--now]
cd "$(dirname "$0")" || exit 1
keep="${KEEP:-$HOME/.l/3f08/keep-modules-1227}" base=🗑️generated/site-trial-release
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
if [ "${1:-}" != "--now" ]; then
  until awk '/SEALED 7bc6452f715a/{sealed=1} sealed && / build: .*PACKAGED/{found=1} END{exit !found}' coordination-1222.md && [ -d "$keep/procedural-new" ]; do sleep 20; done
fi
stage=🗑️generated/new-modules
rm -rf "$stage" && mkdir -p "$stage" || exit 1
folders=() extra=""
for new in "$keep"/*-new; do
  [ -d "$new" ] || continue
  name=$(basename "$new") name=${name%-new}
  target=$(ls -d "$base"/🔌️plugin-modules/*"️$name" "$base"/🧩️extension-modules/*"️$name" "$base"/🧩️extension-modules/*"-$name" 2>/dev/null | head -1)
  [ -n "$target" ] || { echo "no component of the site is named $name"; exit 1; }
  folder=$(basename "$target") source="$new"
  [ -d "$new/$folder" ] && source="$new/$folder"
  ls "$source"/*.core*.wasm >/dev/null 2>&1 || { echo "no core wasm in $source"; exit 1; }
  ln -s "$source" "$stage/$folder"
  folders+=("$folder")
  [ "$name" = procedural ] || extra="$extra-$name"
done
[ -e "$stage/🌀️procedural" ] || { echo "no procedural-new in $keep"; exit 1; }
a="🗑️generated/site-7bc$extra-a" b="🗑️generated/site-7bc$extra-b"
"$bun" graft-module.ts "$base" "$a" "$stage" "${folders[@]}" || exit 1
python3 -I fallback-counters.py "$a" && python3 -I flow-cause.py "$a" && python3 -I fallback-seal.py "$a" || exit 1
rm -rf "$b" && cp -cR "$a" "$b" && python3 -I fallback-owner.py "$b" && python3 -I fallback-memory.py "$b" && python3 -I fallback-seal.py "$b" || exit 1
for site in "$a" "$b"; do
  identity=$(python3 -I -c 'import json,sys;print(json.load(open(sys.argv[1]+"/🔣️site.json")).get("trialIdentity",""))' "$site")
  [ -z "$identity" ] || grep -qF "$identity" "$site"/assets/*.js || { echo "DEAD SITE $site: no bundle expects trialIdentity $identity"; exit 1; }
done
echo "grafted ${folders[*]} into $a $b"
