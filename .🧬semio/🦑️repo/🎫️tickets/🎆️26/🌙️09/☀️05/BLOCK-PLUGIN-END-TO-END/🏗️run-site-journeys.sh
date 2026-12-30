#!/usr/bin/env bash
# run-c.sh <base URL>: every journey for site C, one browser at a time, each only with at least 2.5 GB available
cd /Users/ueli/Documents/semio
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END"
S="$T/🗑️generated/${SITE:-journey-c}"; mkdir -p "$S"; URL="$1"
ready() { local d=$((SECONDS+180)); until repo capacity status 2>/dev/null | grep -q "Memory guard: calm"; do [ $SECONDS -gt $d ] && return 1; sleep 5; done
  python3 -c "
import subprocess,re,sys
o=subprocess.run(['vm_stat'],capture_output=True,text=True).stdout
g=lambda k:int(re.search(k+r':\s+(\d+)',o).group(1))
sys.exit(0 if (g('Pages free')+g('Pages inactive')+g('Pages speculative')+g('Pages purgeable'))*16384>=2560*1048576 else 1)"; }
journey() { local e="$1" g="$2" steps; case $g in
  A) steps="rename, shown in inspector;rename, shown in canvas or viewport;undo rename;redo rename";;
  B) steps="add connection point;select it in the canvas or viewport;delete it;undo delete";;
  C) steps="add connection point;reload keeps the document";;
  D) steps="switch example;edit, switch example, undo brings the edited document back";;
  E) steps="export and re-import";;
  F) steps="a fresh profile opens an unedited and an edited export";;
  N) steps="cancel an import halfway";;
  O) steps="a damaged file is refused with a visible message";;
  esac
  ready || { echo "SKIPPED $e $g: not enough memory"; return; }
  SEMIO_JOURNEY_VIEWPORT="${VIEW:-1440x900}" SEMIO_JOURNEY_SHOTS="$S" SEMIO_JOURNEY_STEPS="$steps" node "$T/🧪️edit-journey.ts" "$URL" "$e" > "$S/$e-$g.log" 2>&1
  echo "== $e $g exit $?"; grep -v "^ *locator\|the page was closed" "$S/$e-$g.log" | cut -c1-500; }
extra() { ready || { echo "SKIPPED $1: not enough memory"; return; }; SEMIO_JOURNEY_SHOTS="$S" node "$T/🧪️edit-extras.ts" "$URL" "$1" 2>&1 | grep -v "^ *at \|^     buttons\|^     menus" | cut -c1-500; }
export_() { ready || { echo "SKIPPED export $1: not enough memory"; return; }; SEMIO_EXPORT_PART="${1#*/}" node "$T/🧪️export-journey.ts" "$URL" "${1%/*}" "$S" 2>&1 | cut -c1-600; }
library() { ready || { echo "SKIPPED library $1: not enough memory"; return; }; node "$T/🧪️library-journey.ts" "$URL" "$S" "${1%/*}" "${1#*/}" 2>&1 | grep -v "^ *at " | cut -c1-900; }
sweep() { ready || { echo "SKIPPED sweep $1: not enough memory"; return; }; node "$T/🧪️press-release-sweep.ts" "$URL" "$S" "$1" 2>&1 | grep "^CHANGED\|^same\|^ERROR\|closed"; }
mesh() { ready || { echo "SKIPPED mesh $1: not enough memory"; return; }; node "$T/🧪️mesh-journey.ts" "$URL" "$1" "$S/mesh-profile" "$S" 2>&1 | cut -c1-500; }
script() { ready || { echo "SKIPPED $*: not enough memory"; return; }; local file="$1"; shift; SEMIO_JOURNEY_SHOTS="$S" node "$T/$file" "$@" 2>&1 | grep -v "^ *at " | cut -c1-900; }
shift
for item in "$@"; do IFS=: read -r kind one two <<< "$item"; case $item in
  leave:*) script 🧪️leave-question.ts "$URL" "$one";;
  import-loss:*) script 🧪️import-loss.ts "$URL" "$S" "$one" "$two";;
  blockfile:*) IFS=: read -r _ route variant formats <<< "$item"; script 🧪️block-file-roundtrip.ts "$URL" "$S" "$route" "$variant" ${formats//,/ };;
  stable:*) script 🧪️stay-stable.ts "$URL" "$S" "$one";;
  new-reload:*) script 🧪️new-reload.ts "$URL" "$S" "$one";;
  switch-after-edit:*) script 🧪️switch-after-edit.ts "$URL" "$S" "$one";;
  members:*) script 🧪️member-neighbours.ts "$URL" "$S" "$one" "$two";;
  persist:*) script 🧪️persist-after-switch.ts "$URL" "$one" "$two";;
  saved-truth:*) script 🧪️saved-truth.ts "$URL" "$S" "$one" block3d;;
  replace-undo:*) script 🧪️replace-undo.ts "$URL" "$S" "$one" "$two";;
  start-time:*) script 🧪️start-time.ts "$URL" "$one" "$two" 2;;
  block*:*) journey "${item%:*}" "${item#*:}";;
  mesh:*) mesh "${item#mesh:}";;
  library:*) library "${item#library:}";;
  sweep=*) sweep "${item#sweep=}";;
  export:*) export_ "${item#export:}";;
  ctrl-click*) for r in block2d block3d block5d; do extra "ctrlclick-$r"; done;;
  *) extra "$item";;
esac; done
