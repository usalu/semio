#!/bin/bash
# 🌙️ Interim acceptance in one go: int-run.sh <site> <a|A|b|B|C> [name]; a and b are the short passes (about 6 minutes) whose steps A and B then skip. One browser at a time; finished steps are skipped on a rerun;
# int-stop.sh (or TERM) ends it at once. Output in 🗑️generated/int/<name>/. SEMIO_RUNTIME_DIAGNOSTICS is never set here (timing runs).
cd "$(dirname "$0")" || exit 1
site=$1 phase=$2 name=${3:-$(basename "$1")} pages="$HOME/Documents/procedural.semio-tech.com"
out="🗑️generated/int/$name"; mkdir -p "$out"; rm -f 🗑️generated/int/STOP; echo $$ > 🗑️generated/int/pid
[ -d "$site" ] || { echo "no site $site"; exit 1; }
step() {
  local id=$1; shift
  [ ! -e 🗑️generated/int/STOP ] || { echo "stopped before $id"; exit 4; }
  [ ! -e "$out/$id.done" ] || return 0
  ./gate.sh || exit 3
  echo "== $id $(date +%H:%M:%S)"; "$@" 2>&1 | grep -v "^    [a-z.A-Z-]* [0-9]* before" | cut -c1-600 | tee -a "$out/$id.log"
  [ -e 🗑️generated/int/STOP ] || : > "$out/$id.done"
}
run() { ./matrix-run.sh "$site" "$@"; }
checks() { local s=$1; node checks.mjs "$site" "$pages" "$out/checks" "$s"; }
case "$phase" in
  a)
    step boot-2d checks cold-2d; step boot-3d checks cold-3d
    for i in 1 2 3; do step "single-$i" ./pill-one.sh "$site" "pill-$name-A" "$i"; done
    step reload-2 env RELOADS=2 ./matrix-run.sh "$site" reload-stall.mjs "$out/reload-2"
    for example in "Parametric Gear" "Mounting Plate"; do step "example-${example// /-}" run examples.mjs "$out/examples.jsonl" 2d "--only=$example"; done
    step export-2d checks export-2d ;;
  b)
    step boot-3d checks cold-3d
    step single3d-1 ./case-one.sh "$site" 3d one "int-$name-3d" 1
    for example in "Box Fillet Preview" "Sphere Box Fuse"; do step "example-${example// /-}" run examples.mjs "$out/examples.jsonl" 3d "--only=$example"; done ;;
  A)
    step boot-2d checks cold-2d; step boot-3d checks cold-3d
    for i in 1 2 3 4 5 6 7 8 9 10; do step "single-$i" ./pill-one.sh "$site" "pill-$name-A" "$i"; done
    for i in 1 2 3 4 5; do step "rapid-$i" ./case-one.sh "$site" 2d rapid "int-$name-rapid" "$i"; done
    step reload run reload-stall.mjs "$out/reload"
    step examples-2d run examples.mjs "$out/examples.jsonl" 2d
    step export-drawing run import-diagnosis.mjs "$out/export-drawing"
    step import run import-final.mjs "$out/import" "$PWD/$(ls 🗑️generated/graft/import-pub/*.semio-archive | head -1)"
    step zoom run zoom-steps.mjs "$out/zoom" ;;
  B)
    for i in 1 2 3 4 5; do step "single3d-$i" ./case-one.sh "$site" 3d one "int-$name-3d" "$i"; done
    step examples-3d run examples.mjs "$out/examples.jsonl" 3d
    step export-3d checks export-3d
    step tools-3d run tools-3d-browser-steps.mjs
    step graph-ux checks graph-ux ;;
  C)
    step upgrade checks upgrade; step german checks german; step start checks start; step switch checks switch; step edit checks edit; step overlap checks overlap
    step acceptance node acceptance.mjs "$site" --profiles desk-dark-en,phone-light-de ;;
  *) echo "int-run.sh <site> <a|A|b|B|C> [name]"; exit 2 ;;
esac
echo "PHASE $phase DONE $(date +%H:%M)"
