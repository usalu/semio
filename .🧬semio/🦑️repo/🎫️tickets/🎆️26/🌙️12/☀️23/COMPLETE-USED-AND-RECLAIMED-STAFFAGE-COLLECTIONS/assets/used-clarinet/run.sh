#!/bin/zsh
# 🔁️ Regenerates the candidate and runs one tool on it through the slot limiter: `./run.sh validate|sheet|2d|check|gen [args…]`, printing the last lines only.
HERE=${0:A:h}
K=${HERE:h:h}
T="$K/../../../🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
T=${T:A}
S="$K/../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"
S=${S:A}
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$HERE/🔣️.json"
tool=$1; shift
cd "$HERE" && python3 author-used-clarinet.py $( [[ -f areas.json ]] && echo areas.json ) > /tmp/used-clarinet-gen.txt || exit 1
[[ $tool == gen ]] && { cat /tmp/used-clarinet-gen.txt; exit 0; }
cd "$T"
case $tool in
  validate) python3 "$K/slot.py" $BUN r3-validate.ts --file "$C" "$@" 2>&1 | cut -c1-${CUT:-700} | tail -${TAIL:-30} ;;
  sheet) python3 "$K/slot.py" $BUN r3-sheet.ts --file "$C" "$@" 2>&1 | tail -2 ;;
  2d) python3 "$K/slot.py" $BUN r3-2d.ts --file "$C" "$@" 2>&1 | tail -2 ;;
  check) python3 "$K/slot.py" $BUN "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" "$@" 2>&1 | cut -c1-700 | tail -${TAIL:-12} ;;
esac
