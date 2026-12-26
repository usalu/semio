#!/bin/sh
# Required laws before deploy, one job each, through the capacity gate, on ~/.frz/ccx. usage: sh laws-1226.sh [step…]
# Logs: 🗑️generated/laws/<step>.log; summary: 🗑️generated/laws/summary.txt (passed, failed, not run by step).
T=$(cd "$(dirname "$0")" && pwd); O="$T/🗑️generated/laws"; mkdir -p "$O"
export SNAPSHOT="${SNAPSHOT:-$HOME/.frz/ccx}" TMPDIR="$HOME/.frz/tmp-converge"; mkdir -p "$TMPDIR"
M='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml'
pre() { for p in "$@"; do printf ' -p semio-s-artifact-bim-model-%s' "$p"; done; }
step() {
  name=$1; shift; echo "$(date +%T) start $name" >> "$O/summary.txt"
  sh "$T/converge-check-snapshot.sh" cargo test -j 1 --no-fail-fast "$@" > "$O/$name.log" 2>&1 &
  run=$!; key=
  while kill -0 $run 2>/dev/null; do
    sleep 60
    repo capacity status 2>/dev/null | awk '$1=="[capacity]" && $2=="waiting" && $4=="cargo:" {print $3, $NF}' | while read key pid; do
      p=$pid; while [ "$p" -gt 1 ] 2>/dev/null; do [ "$p" = "$run" ] && { repo scheduler prioritize "$key" >/dev/null 2>&1; break; }; p=$(ps -o ppid= -p "$p" | tr -d ' '); done
    done
    [ "$(df -g "$HOME" | awk 'NR==2{print $4}')" -lt 12 ] && { echo "$name stopped: disk under 12 GiB" >> "$O/summary.txt"; kill -INT $run; }
  done
  wait $run; code=$?
  echo "$(date +%T) end $name exit $code" >> "$O/summary.txt"
  awk -v s="$name" '/^test result:/{p+=$4; f+=$6; n++} /^error: could not compile|broker closed/{c++} END{printf "%s: %d test binaries, passed %d, failed %d, build errors %d\n", s, n, p, f, c}' "$O/$name.log" >> "$O/summary.txt"
}
want() { [ $# = 1 ] && return 0; s=$1; shift; for a in "$@"; do [ "$a" = "$s" ] && return 0; done; return 1; }
for s in cold placement ownership supersession pin-mirror; do
  want "$s" "$@" || continue
  case $s in
    cold) step cold --manifest-path "$M" $(pre incremental-tests family-tests tests-3 tests-4) -- cold ;;
    placement) step placement --manifest-path "$M" $(pre tests-3 tests-4 gestures-tests gestures-editing-tests) -- placed placement ;;
    ownership) step ownership --manifest-path Cargo.toml -p semio-plugin-runtime-ops --features original-actor-context-testing --test original-surface-view-read -- original_manifest ;;
    supersession) step supersession --manifest-path Cargo.toml -p semio-os-store-initialization-replay --lib -- native_supersession ;;
    pin-mirror) step pin-mirror --manifest-path "$M" $(pre tests-5) -- mirror pinned ;;
  esac
done
echo "$(date +%T) done" >> "$O/summary.txt"; grep -E ': [0-9]+ test binaries' "$O/summary.txt"
