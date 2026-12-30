#!/bin/sh
# 🧷️ The joint round after turn 7: brings the copy to the live state and applies 0c, 7-owners, 8 and P0-test-repairs to it. Writes only into the copy.
# sh round-7.sh refresh | turn7 | apply | check | own | p0 | turn14 | cli | repaired-p0 | repaired-turn14 | projection | law | cli-again | measure | profile     (turn7 rehearses the wiring of turn 7 in the copy while it is not live yet)
set -eu
N=$(cd "$(dirname "$0")" && pwd); T=$(cd "$N/../.." && pwd); R=$(cd "$T" && git rev-parse --show-toplevel)
S=/private/tmp/claude-501/s/978791244349/scratchpad; C="$S/tree"
[ -f "$C/CLAUDE.md" ] && [ "$C" != "$R" ] || { echo "the copy is missing"; exit 2; }
OWN="repo-graph-registry repo-graph-generation-reader repo-command-build repo-mcp"
P0="repo-runtime-adoption repo-cargo-generated-sources repo-cargo-request"
TURN14="process-identity repo-cache-gc-decision repo-cache-gc-reader repo-cache-status repo-fleet-status-reader-workers checkout-snapshot-lease repo-cli-cache-status-command semio-plugin-describe-emitter"
COMPILED="replica-daemon replica-engine-persist"
B=/private/tmp/claude-501/s/021920679700/scratchpad/quiet/native-run
export JOBS="${JOBS:-3}"
drop() { find "$B" -type f -perm -u+x -size +1024k ! -name '*.dylib' ! -name '*build*script*' ! -name '*.rlib' ! -name '*.rmeta' ! -name '*.o' -print -delete | wc -l | tr -d ' '; }
each() {
  worst=0
  for c in "$@"; do
    echo "=== $c"; status=0; sh "$N/check.sh" test "round-7-$c" "$c" > "$S/round-7.out" 2>&1 || status=$?; cat "$S/round-7.out"
    echo "test programs deleted: $(drop)"; ! grep -qE '^(stopped: |less than)' "$S/round-7.out" || return 3
    [ "$status" -eq 0 ] || worst=1
  done
  return $worst
}
case "${1:-}" in
refresh)
  mkdir -p "$S/none"; python3 -I "$S/bring.py" "$S" "$R" "$S/none" > "$S/bring.log"
  grep -c '^brought' "$S/bring.log" || :; sed -n 's/^LEFT only copy …//p' "$S/bring.log" | while IFS= read -r f; do rm -f "$C/$f"; echo "removed from the copy: $f"; done;;
turn7)
  P="$C/${T#"$R/"}/ports/command-speed"; mkdir -p "$P"; cp -R "$T/ports/command-speed/." "$P/"
  for f in apply apply-local apply-reads apply-claims apply-reading apply-tasks; do echo "== $f"; (cd "$C" && python3 -B "$P/$f.py" | tail -3); done;;
apply)
  cd "$C"
  for p in "$N/0c-pin-toolchains.patch" "$N/7-owners.patch" "$N/7a-inputs-refuse.patch" "$N/8-mcp.patch" "$T/ports/outcome-packages/P0-test-repairs.patch"; do
    patch -p1 --dry-run -s -N < "$p" > "$S/round.log" 2>&1 || { echo "does not fit: $p"; cat "$S/round.log"; exit 1; }
    patch -p1 -s -N --no-backup-if-mismatch < "$p"; echo "applied ${p##*/}"
    python3 -I - "$p" <<'PY'
import sys,os
new=None; count=0; made=[]
for line in open(sys.argv[1],encoding="utf-8",newline=""):
    if line.startswith("--- "): fresh=line.startswith("--- /dev/null")
    elif line.startswith("+++ b/"): path=line[6:].split("\t")[0].rstrip("\n"); made.append([path,fresh,0])
    elif line.startswith("+") and made: made[-1][2]+=len(line[1:].encode())
wrong=[p for p,fresh,size in made if not os.path.exists(p) or fresh and abs(os.path.getsize(p)-size)>1]
if wrong: sys.exit("not as in the patch: "+", ".join(wrong))
PY
  done;;
check) sh "$N/check.sh" check round-7-check $OWN $P0 $TURN14 $COMPILED repo-cli;;
own) each $OWN;;
p0) each $P0;;
turn14) each $TURN14;;
cli) TARGETS=--lib sh "$N/check.sh" test round-7-cli-lib repo-cli || :; echo "test programs deleted: $(drop)"; TARGETS="--bins --tests" sh "$N/check.sh" test round-7-cli-rest repo-cli || :; echo "test programs deleted: $(drop)";;
repaired-p0) each repo-cargo-generated-sources repo-cargo-request;;
repaired-turn14) each repo-cache-gc-decision repo-cache-gc-reader checkout-snapshot-lease semio-plugin-describe-emitter;;
projection) WORK="🧰️framework" sh "$N/check.sh" test round-7-projection schema-projection -- typegen_tests::exports_typescript_bindings; echo "test programs deleted: $(drop)";;
law)
  law="$T/ports/native-suite-law/1-say-why.patch"
  sh "$N/check.sh" test round-7-law-before repo-test-file-plan -- native_law_inside || :
  (cd "$C" && patch -p1 -s -N --no-backup-if-mismatch < "$law")
  sh "$N/check.sh" test round-7-law-after repo-test-file-plan -- native_law_inside || :
  (cd "$C" && patch -p1 -s -R --no-backup-if-mismatch < "$law"); echo "test programs deleted: $(drop)";;
cli-again)
  TARGETS=--lib sh "$N/check.sh" test round-7-cli-lib repo-cli || :
  TARGETS="--test start-budget" sh "$N/check.sh" test round-7-cli-budget repo-cli || :; echo "test programs deleted: $(drop)";;
measure)
  TARGETS="--lib --no-run" sh "$N/check.sh" test round-7-measure repo-cli
  program=$(sed -n 's/.*Executable .*(\(.*\))$/\1/p' "$S/logs/round-7-measure.log" | tail -1)
  case "$program" in /*) ;; *) program="$C/$program";; esac
  [ -x "$program" ] || { echo "no test program: $program"; exit 1; }
  cd "$C/🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust"
  for run in 1 2 3; do echo "--- process $run"; HOME="$S/build-home" /usr/bin/time -l "$program" --ignored --nocapture --exact "$("$program" --list --ignored 2>/dev/null | sed -n 's/^\(.*measures_the_declared_plan_of_a_real_crate_target\): test$/\1/p')" 2>&1 | grep -vE "page|swaps|block|messages|signals|context|shared|unshared|average|^$"; done
  echo "test programs deleted: $(drop)";;
profile)
  grep -q uses_local_component_profile "$C/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🦀️.rs" || for p in 4-profile 5-profile-vectors; do (cd "$C" && patch -p1 -s -N --no-backup-if-mismatch < "$T/ports/outcome-packages/red-tests/$p.patch") || exit 1; echo "applied $p"; done
  each semio-repo-build-profile repo-cargo-request;;
*) echo "usage: sh round-7.sh refresh|turn7|apply|check|own|p0|turn14|cli|repaired-p0|repaired-turn14|projection|law|cli-again|measure|profile"; exit 2;;
esac
