#!/bin/sh
# 🧷️ The round after turn 17: compiles and tests 7b, 7c, 11, 11a, the producer half of 11a and 11b in a fresh copy. Writes only into the copy.
# sh round-17.sh fit | clone | apply | check | small | cli-lib | cli-rest
set -eu
N=$(cd "$(dirname "$0")" && pwd); T=$(cd "$N/../.." && pwd); R=$(cd "$T" && git rev-parse --show-toplevel)
S=/private/tmp/claude-501/s/978791244349/scratchpad; C="$S/tree"; B=/private/tmp/claude-501/s/021920679700/scratchpad/quiet/native-run
SMALL="repo-graph-registry repo-graph-generation-reader repo-graph-native-stage repo-graph-producer"
CONFORMANCE=Library/Caches/semio/inference-conformance
export JOBS="${JOBS:-2}" RUSTUP_AUTO_INSTALL=0
drop() { find "$B" -type f -perm -u+x -size +1024k ! -name '*.dylib' ! -name '*build*script*' ! -name '*.rlib' ! -name '*.rmeta' ! -name '*.o' -print -delete | wc -l | tr -d ' '; }
stack() { for p in 7b-dependencies 7c-owner-runs 11-owner-commands 11a-relative-commands 11a-producer-half 11b-proofs; do echo "$N/$p.patch"; done; }
conformance() { [ -d "$S/build-home/$CONFORMANCE" ] || { mkdir -p "$S/build-home/${CONFORMANCE%/*}"; cp -cR "$HOME/$CONFORMANCE" "$S/build-home/$CONFORMANCE"; }; }
case "${1:-}" in
clone)
  [ -s "$R/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚚️input-inference/🦀️.rs" ] || { echo "the split of the graph producer is not live"; exit 1; }
  [ "$(df -k /System/Volumes/Data | awk 'END {print $4}')" -ge 16777216 ] || { echo "less than 16 GiB free"; exit 3; }
  python3 -I "$N/clone-copy.py" "$R" "$C";;
apply)
  cd "$C"
  stack | while IFS= read -r p; do patch -p1 -s -N --no-backup-if-mismatch < "$p" || { echo "does not fit: $p"; exit 1; }; echo "applied ${p##*/}"; done;;
fit)
  F="$S/fit"; [ ! -e "$F" ] || { echo "exists already: $F"; exit 1; }; mkdir "$F"; cd "$R"
  stack | while IFS= read -r p; do sed -nE 's/^(---|\+\+\+) [ab]\/([^	]*).*/\2/p' "$p"; done | sort -u | while IFS= read -r f; do [ ! -f "$f" ] || { mkdir -p "$F/$(dirname "$f")"; cp -c "$f" "$F/$f"; }; done
  cd "$F"; stack | while IFS= read -r p; do patch -p1 -N --verbose --no-backup-if-mismatch < "$p" > "$S/fit.log" 2>&1 && echo "fits ${p##*/} $(grep -cE '^Hunk .*(offset|fuzz)' "$S/fit.log" || :) moved" || { echo "DOES NOT FIT ${p##*/}"; grep -vE '^patching' "$S/fit.log"; }; done
  [ -n "${KEEP:-}" ] || rm -rf "$S/fit" "$S/fit.log";;
check) sh "$N/check.sh" check round-17-check $SMALL repo-cli;;
small) worst=0; for c in $SMALL; do echo "=== $c"; sh "$N/check.sh" test "round-17-$c" "$c" || worst=1; echo "test programs deleted: $(drop)"; done; exit $worst;;
cli-lib) conformance; status=0; TARGETS=--lib sh "$N/check.sh" test round-17-cli-lib repo-cli || status=$?; [ -n "${KEEP:-}" ] || echo "test programs deleted: $(drop)"; exit $status;;
cli-rest) conformance; status=0; TARGETS="--bins --tests" sh "$N/check.sh" test round-17-cli-rest repo-cli || status=$?; echo "test programs deleted: $(drop)"; exit $status;;
*) echo "usage: sh round-17.sh fit|clone|apply|check|small|cli-lib|cli-rest"; exit 2;;
esac
