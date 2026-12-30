#!/bin/sh
# 🪨️ Plan B for hand edits in stage overlays: a base lock that the land-overlays collector (live and staged) respects, so it takes nothing of this checkout.
# usage: overlay-keep.sh            dry run: shows the effect on an invented base with live's own function, changes nothing of ours
#        overlay-keep.sh apply      marks the real base and starts the process that holds it (3 days)
#        overlay-keep.sh check      read only: asks live's own function, and says whether the holder is still our process
#        overlay-keep.sh release    ends that process and removes the mark
# Does not stop the disk emergency (it looks at each overlay's own file lock and keeps only the 3 newest).
live=/Users/ueli/Documents/semio
base=$HOME/.l/3f08
mark=hand-edits-keep.lock
ask() {
  bun=$(ls -d "$live"/.cache/b/t/m/bun/*/bun | head -1)
  "$bun" -e 'const m=await import(process.argv[1]);console.log(process.argv[2],"base locked =",m.landOverlayBaseLockedV1(process.argv[2],pid=>{try{process.kill(pid,0);return true;}catch{return false;}}))' "$live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🏷️checkout/🟦️.ts" "$1"
}
holder() {
  pid=$(cat "$base/$mark/pid" 2>/dev/null) || { echo "no mark: nothing is held"; return 1; }
  case "$(ps -o command= -p "$pid")" in
    "sleep 259200") echo "holder $pid is our sleep, started $(ps -o lstart= -p "$pid")"; return 0 ;;
    "") echo "holder $pid is DEAD: the mark counts as abandoned, the clean-up goes on"; return 1 ;;
    *) echo "holder $pid is ANOTHER process (number reused): the base stays locked until release"; return 1 ;;
  esac
}
case "${1:-dry}" in
  dry)
    scratch=$(mktemp -d "${TMPDIR:-/tmp}/keep.XXXXXX") || exit 1
    mkdir "$scratch/st-agent-000000"; ask "$scratch"
    mkdir "$scratch/$mark"; echo $$ > "$scratch/$mark/pid"; echo "with the mark:"; ask "$scratch"
    rm "$scratch/$mark/pid"; rmdir "$scratch/$mark" "$scratch/st-agent-000000" "$scratch"
    echo "the real base today:"; ask "$base" ;;
  apply)
    mkdir "$base/$mark" || exit 1
    nohup sleep 259200 >/dev/null 2>&1 &
    echo $! > "$base/$mark/pid"; ask "$base"; holder
    echo "NOTE: the mark holds only while that process lives. If it is ended or the Mac restarts, the clean-up goes on as before (unless the number is reused). It ends by itself after 3 days. It does not stop the disk emergency. Check again with: $0 check"
    echo "HINWEIS: Die Markierung gilt nur, solange dieser Prozess lebt. Endet er oder startet der Mac neu, läuft die Bereinigung wieder (außer die Nummer wird neu vergeben). Er endet nach 3 Tagen von selbst. Den Plattennotfall hält sie nicht auf." ;;
  check) ask "$base"; holder ;;
  release)
    pid=$(cat "$base/$mark/pid") || exit 1
    case "$(ps -o command= -p "$pid")" in "sleep 259200") kill "$pid" ;; esac
    rm "$base/$mark/pid"; rmdir "$base/$mark"; ask "$base" ;;
  *) echo "usage: overlay-keep.sh [apply|check|release]" >&2; exit 2 ;;
esac
