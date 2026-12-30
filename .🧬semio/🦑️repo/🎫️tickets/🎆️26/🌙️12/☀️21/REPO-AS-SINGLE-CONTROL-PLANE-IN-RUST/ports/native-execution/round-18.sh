#!/bin/sh
# 🧷️ The joint round for with-outcomes/after-packages.patch (cacheable-outputs, 7d, 12, 13, 14, 16 and 17 on top of the outcome packages): compiles and tests them in a fresh copy of the live tree. Writes only into the copy; delete the copy with the full path afterwards.
# sh round-18.sh fit | clone | apply | check | build|run | typescript
set -eu
N=$(cd "$(dirname "$0")" && pwd); T=$(cd "$N/../.." && pwd); R=$(cd "$T" && git rev-parse --show-toplevel)
S=/private/tmp/claude-501/s/978791244349/scratchpad; C="$S/tree"; Q=/private/tmp/claude-501/s/021920679700/scratchpad/quiet/native-run
SMALL="repo-cli-command-tree repo-graph-native-stage repo-graph-producer repo-graph-generation-reader repo-library-build-graph"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
CONFORMANCE=Library/Caches/semio/inference-conformance
export JOBS="${JOBS:-2}" RUSTUP_AUTO_INSTALL=0 GOTOOLCHAIN=local SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off CARGO_NET_OFFLINE=true
room() { [ "$(df -k /System/Volumes/Data | awk 'END {print $4}')" -ge 15728640 ] || { echo "less than 15 GiB free"; exit 3; }; }
drop() { find "$Q" -type f -perm -u+x -size +1024k ! -name '*.dylib' ! -name '*build*script*' ! -name '*.rlib' ! -name '*.rmeta' ! -name '*.o' -print -delete | wc -l | tr -d ' '; }
conformance() { [ -d "$S/build-home/$CONFORMANCE" ] || { mkdir -p "$S/build-home/${CONFORMANCE%/*}"; cp -cR "$HOME/$CONFORMANCE" "$S/build-home/$CONFORMANCE"; }; }
stack() { echo "$N/with-outcomes/after-packages.patch"; echo "$N/18-plan-refusal-exit.patch"; echo "$N/19-two-red-tests.patch"; echo "$N/20-dry-run-without-waiting.patch"; echo "$N/21-readable-native-seal.patch"; }
direct() { # programs handed to rustc one by one: no workspace crate, so no `-p` build sees them
  m="$C/🧰️framework/🛍️products/🦑️repo/🔨️modules"; g="$C/$L/🚦️rustc-gate"; o="$Q/direct"; bad=0; mkdir -p "$o" "$S/direct-tmp"
  b=$(dirname "$(rustup which --toolchain "$(sed -n 's/^channel = "\(.*\)"/\1/p' "$C/rust-toolchain.toml")" rustc)")
  one() { n=$1; shift; RUSTC_WRAPPER= "$b/rustc" "$@" > "$S/logs/direct-$n.log" 2>&1 && echo "compiles: $n" || { echo "does not compile: $n"; grep -A8 '^error' "$S/logs/direct-$n.log" | head -40; bad=1; }; }
  one gate --edition 2024 -O --crate-name rustc_gate -C debuginfo=0 -C panic=abort -o "$o/rustc-gate" "$g/🦀️.rs"
  one gate-tests --edition 2024 --crate-name rustc_gate_tests -C debuginfo=0 -o "$o/gate-tests" "$g/🧪️tests/🦀️.rs"
  [ $bad = 1 ] || { PATH="$b:$PATH" TMPDIR="$S/direct-tmp" RUSTC_GATE_BIN="$o/rustc-gate" perl -e 'alarm 300; exec @ARGV' "$o/gate-tests" > "$S/logs/direct-gate-run.log" 2>&1 && echo "gate tests pass" || { echo "gate tests fail"; tail -20 "$S/logs/direct-gate-run.log"; bad=1; }; }
  SEMIO_SEED_ROOT=/r SEMIO_SEED_LAUNCHER_VERSION=0 SEMIO_SEED_RUNTIME=/b SEMIO_SEED_BUILD=/e SEMIO_SEED_WORKSPACE=/w SEMIO_SEED_REGISTRY=/g SEMIO_SEED_AUTHORITY_SHA256=0 one installer-start --edition=2024 --crate-type=bin --crate-name repo_seed --emit=metadata -o "$o/seed.rmeta" "$m/🚀️launcher/📥️install/🦀️.rs"
  one watcher --edition=2021 --crate-type=bin --crate-name semio_repo_watch --emit=metadata -o "$o/watch.rmeta" "$C/$L/🏡️resident/🔭️watch/🦀️rust/🦀️.rs"
  rm -f "$o/rustc-gate" "$o/gate-tests" "$o/seed.rmeta" "$o/watch.rmeta"; return $bad; }
ran() { for t in test-file-verdict raw-verb-help installed-startup-observations native-startup start-budget; do ls "$S/logs/round-18/test-$t-"*.log > /dev/null 2>&1 || { echo "did not run: $t"; return 1; }; done; grep -rh "every_declared_command_has_one_action_and_every_action_a_declaration" "$S/logs/round-18" || { echo "the command tree test did not run"; return 1; }; }
case "${1:-}" in
fit) F="$S/fit-18"; [ ! -e "$F" ] || { echo "exists already: $F"; exit 1; }; status=0; python3 -I "$N/chain-check.py" "$R" "$F" || status=$?; rm -rf "$S/fit-18"; exit $status;;
clone) room; [ ! -e "$C" ] || { echo "exists already: $C"; exit 1; }; python3 -I "$N/clone-copy.py" "$R" "$C";;
apply) cd "$C"; stack | while IFS= read -r p; do patch -p1 -E -s -N --no-backup-if-mismatch < "$p" || { echo "does not fit: $p"; exit 1; }; echo "applied ${p##*/}"; done;;
check) sh "$N/check.sh" check round-18-check $SMALL repo-cli;;
build) conformance; rm -rf "$S/logs/round-18"; status=0; STAGE=build sh "$N/check.sh" together round-18 $SMALL repo-cli || status=$?; direct || status=1; exit $status;;
run) status=0; STAGE=run sh "$N/check.sh" together round-18 $SMALL repo-cli || status=$?; ran || status=1; [ -n "${KEEP:-}" ] || echo "test programs deleted: $(drop)"; exit $status;;
typescript)
  [ -e "$C/node_modules" ] || sh "$N/link-packages.sh" "$R" "$C"
  mkdir -p "$C/.cache/f/host-log" "$S/ts-home" "$S/ts-artifacts" "$S/logs"; worst=0; cd "$C"
  for f in 🚀️bootstrap/⌨️cli/🧪️tests/🟦️.ts 🧭️invocation/🧪️tests/🛰️plan/🟦️.ts 🧭️invocation/🏃️run/📦️dependency-capacity/🧪️tests/🟦️.test.ts 📤️arguments/🧪️tests/🟦️.ts 📤️arguments/🧪️tests/⚖️contracts/🟦️.ts 🕸️graph/🕰️generations/🧪️tests/🗜️runtime/🟦️.ts 🕸️graph/📥️inference/🎯️target-policy/🧪️tests/🟦️.ts; do
    log="$S/logs/round-18-ts-$(printf %s "$f" | cksum | cut -d' ' -f1)"
    HOME="$S/ts-home" SEMIO_TEST_ARTIFACT_DIR="$S/ts-artifacts" SEMIO_REPO_DOWNLOADS=off SEMIO_REPO_SELF_REINSTALL=off CARGO_NET_OFFLINE=true SEMIO_TEST_PYTHON_BINARY="${PYTHON:?an interpreter of the provisioned environment}" sh "$T/one-at-a-time.sh" "${BUN:?the pinned bun}" --no-install test "./$L/$f" > "$log" 2>&1 || worst=1
    echo "== $f"; grep -E '^\(fail\)|^ *[0-9]+ (pass|fail)' "$log" || :
  done
  python3 -I "$N/compare-graphs.test.py" "$C" || worst=1
  exit $worst;;
*) echo "usage: sh round-18.sh fit|clone|apply|check|build|run|typescript"; exit 2;;
esac
