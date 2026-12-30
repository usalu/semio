#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
export SEMIO_REPO_SELF_REINSTALL=off
# measure.sh <overlay root of ui-closure-stage>: native TypeScript 7.0.2 over three UI root lists, live tree then overlay, one compiler at a time.
# The overlay comes from `repo stage typecheck ~/.local/share/semio/ui-closure-stage` (its first output line names it). Run it through hub-slot.
here=/private/tmp/claude-501/s/790779856170/scratchpad/ui
tc=/private/tmp/claude-501/s/790779856170/scratchpad/tc
live=/Users/ueli/Documents/semio
overlay=${1:?overlay root}
compiler=$live/node_modules/@typescript/typescript-darwin-arm64/lib/tsc
for name in uipart0 ui-tsx; do
  for side in overlay; do
    if [ "$side" = live ]; then root=$live; else root=$overlay; fi
    python3 -I - "$tc/native-st-$name-w.json" "$here/$name-$side.json" "$live" "$root" <<'P'
import sys
source,target,live,root=sys.argv[1:]
open(target,"w",encoding="utf8").write(open(source,encoding="utf8").read().replace(live+"/",root+"/"))
P
    GOMEMLIMIT=3192MiB nice -n 10 /usr/bin/time -l "$compiler" -p "$here/$name-$side.json" --checkers 1 --extendedDiagnostics > "$here/$name-$side.out" 2> "$here/$name-$side.time"
    echo "$name $side exit=$? $(awk '/^Files:/{printf "files=%s",$2}' "$here/$name-$side.out") $(awk '/peak memory footprint/{printf "footMB=%d",$1/1048576}' "$here/$name-$side.time") errors=$(grep -c 'error TS' "$here/$name-$side.out")"
  done
done
