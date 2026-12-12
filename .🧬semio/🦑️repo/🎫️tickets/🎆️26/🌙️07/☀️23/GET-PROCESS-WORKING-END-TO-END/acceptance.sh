#!/bin/zsh
# ✅️ Reproducible acceptance of the Process plugin: TS target + typecheck, every Rust workspace's tests (incl. descriptor freshness), optional hub wasm rebuild + publish (ACC_BUILD=1), and all browser scenarios against the published hub.
# Each underlying command's own exit status is recorded in $G/acc-$V-status.txt (no output filter sits between a command and its status); the script exits non-zero when any check fails or is missing.
# Usage: V=<tag> [ACC_BUILD=1] [ACC_ONLY="ts rust hub browser"] ./acceptance.sh
T=${0:A:h}
R=${T:h:h:h:h:h:h:h}
G="$T/🗑️generated"
B=${BUN_BINARY:-$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)} || exit $?
export PATH="${B:h}:$PATH" SEMIO_LANGUAGE=en
ONLY=${ACC_ONLY:-"ts rust hub browser"}
gates=(${=ONLY})
for gate in $gates; do
  case "$gate" in
    ts|rust|hub|browser) ;;
    *) printf 'Unknown acceptance gate %s\n' "$gate" >&2; exit 2 ;;
  esac
done
if (( ! ${#gates} )); then
  printf 'Select at least one acceptance gate\n' >&2
  exit 2
fi
V=${V:-acc}; S=$G/acc-$V-status.txt; mkdir -p $G; : > $S
record() { echo "$1 status=$2 $(date +%T)" >> $S; }
want() { (( ${gates[(Ie)$1]} > 0 )); }

P=$R/✏️s/🔌️plugins/🏭️process
X=$P/🗿️artifacts/🧊️process3d
H=$R/🌎️hub/🧩️compositions/🏭️process
D=$R/🌎️hub/🧩️compositions/🎪️demonstrator
O=$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/📦️packages/🦀️rust
# Cargo variables are scoped to the plain cargo steps: exported, they would reach the repo-owned compiler of `repo run`, which refuses an ambient CARGO_PROFILE_*.

cargo_step() { # name dir args...
  local name=$1 dir=$2; shift 2
  local log=$G/acc-$V-rust-$name.txt
  ( cd "$dir" && CARGO_BUILD_RUSTC_WRAPPER="$T/native-acceptance-rustc.sh" CARGO_TARGET_DIR=$G/native-tests/target CARGO_BUILD_BUILD_DIR=$G/native-tests/build CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off repo capacity run --memory=${ACC_MEMORY:-4096} --cpu=${CARGO_ACCEPTANCE_CPU:-2} -- "$T/hub-cargo.sh" test --no-fail-fast "$@" ) > $log 2>&1
  record "rust:$name" $?
}

if want ts; then
  ( cd $R && repo run @semio-tech/process-js:test ) > $G/acc-$V-ts-process-js.txt 2>&1; record "ts:process-js:test" $?
  ( cd $R && repo typecheck -- "$P/🧪️tests/🔬️typescript-package-commands/🟦️.ts" "$P/🧪️tests/🧭️dev-route/🟦️.ts" "$P/🧪️tests/🔬️bridge-hub-fixtures/🟦️.ts" "$P/🏭️bridge/📜️script.ts" "$P/📦️packages/🟦️typescript/📜️script.ts" ) > $G/acc-$V-ts-typecheck.txt 2>&1; record "ts:typecheck" $?
fi

if want rust; then
  scoped_memory=${ACC_SCOPED_MEMORY:-${ACC_MEMORY:-3072}}
  ACC_MEMORY="$scoped_memory" CARGO_ACCEPTANCE_CPU=1 cargo_step bridge "$P/🏭️bridge" --workspace
  for e in metal:🔩️metal wood:🪵️wood robotic:🤖️robotic concrete:🧱️concrete; do
    ACC_MEMORY="$scoped_memory" CARGO_ACCEPTANCE_CPU=1 cargo_step "ext-${e%%:*}" "$P/🧩️extensions/${e#*:}" --workspace
  done
  ACC_MEMORY="${ACC_CATALOG_MEMORY:-1536}" CARGO_ACCEPTANCE_CPU=1 cargo_step catalog-json-oracle "$P/🧩️extensions/🧪️tests/🔬️catalog-json/📦️packages/🦀️rust" --workspace
  ACC_MEMORY="$scoped_memory" CARGO_ACCEPTANCE_CPU=1 cargo_step shared-typed-operations "$O" --lib typed_command_full_operation_tests
  CARGO_ACCEPTANCE_CPU=1 RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 cargo_step process3d "$X" --workspace
  cargo_step hub "$H/📦️packages/🦀️rust" -p semio-hub-process -p semio-hub-process-viewer-app -p semio-hub-process-editor-app
  cargo_step hub-descriptor "$H/🧩️component/📦️packages/🦀️rust" descriptor_is_fresh
  cargo_step demonstrator-descriptor "$D/🧩️component/📦️packages/🦀️rust" descriptor_is_fresh
fi

if want hub; then
  if [ -n "$ACC_BUILD" ]; then
    pair_published=1
    for component in process process-extension-robotic; do
      ( cd "$T" && HUB_CPU=${HUB_CPU:-4} HUB_ATTEMPTS=3 ./hub-build.sh "$component" )
      s=$?; record "hub:$component:build" "$s"
      if [ "$s" -eq 0 ]; then
        ( cd "$R" && "$B" "$T/publish-hub.ts" "$component" ) > "$G/acc-$V-publish-$component.txt" 2>&1
        s=$?; record "hub:$component:publish" "$s"
      fi
      [ "$s" -eq 0 ] || pair_published=0
    done
    if [ "$pair_published" -eq 1 ]; then
      "$B" "$T/activate-published-process.ts" > "$G/acc-$V-activate.txt" 2>&1
      record "hub:activate" $?
    fi
  fi
fi

ready=1
if want hub || want browser; then
  served=$(cd "$R" && "$B" "$T/publish-hub.ts" process --verify --with-provenance 2> "$G/acc-$V-verify-process.txt")
  s=$?; record "hub:process:served-is-built sha=${served:0:12}" "$s"; [ "$s" -eq 0 ] || ready=0
  robotic=$(cd "$R" && "$B" "$T/publish-hub.ts" process-extension-robotic --verify --with-provenance 2> "$G/acc-$V-verify-robotic.txt")
  s=$?; record "hub:process-extension-robotic:served-is-built sha=${robotic:0:12}" "$s"; [ "$s" -eq 0 ] || ready=0
  curl -sf -o /dev/null http://127.0.0.1:6022/
  s=$?; record "hub:dev-server-6022" "$s"; [ "$s" -eq 0 ] || ready=0
  "$B" "$T/activate-published-process.ts" --verify > "$G/acc-$V-served-publication.txt" 2>&1
  s=$?; record "hub:activated-publication" "$s"; [ "$s" -eq 0 ] || ready=0
fi

if want browser && [ "$ready" -eq 1 ]; then
  if [[ -n "$ACC_BROWSER_LIGHT_MEMORY" && ! "$ACC_BROWSER_LIGHT_MEMORY" =~ '^[1-9][0-9]{0,5}$' ]]; then
    print -u2 -- "ACC_BROWSER_LIGHT_MEMORY must be a positive number of MB"
    record "browser:light-memory-invalid" 1
    exit 1
  else
    run_browser_action_group() {
      local group=$1 pairs
      case "$group" in
        1) pairs="historyedit:9533 world:9534 machines-all:9535 machines-update:9536 machines:9548" ;;
        2) pairs="panels:9533 docs:9534 place:9535" ;;
        3) pairs="steps:9533 transfer:9534 history:9535 viewer:9536 responsive:9541 locale:9542 tutorial-recording:9544 remove-workshop-machine:9551 drop-step:9552 place-de:9566 remove-workshop-machine-de:9567" ;;
        4) pairs="machines-import:9533 machines-closed-glb:9540 machines-metal:9534 machines-concrete:9535 machines-robotic:9536 reconnect:9543 edited-roundtrip:9545 viewer-copy:9546 constraints:9550" ;;
        5) pairs="cdiag:9553 cdiag2:9554 cdiag3:9555 idiag:9556 mdiag:9557 mexplore:9558 open:9559" ;;
        6) pairs="pldiag:9560 transferdiag:9562 vdiag:9563 wu:9564 hprobe:9565 viewer-close-diagnostic:9547" ;;
      esac
      if [[ -n "$ACC_BROWSER_LIGHT_MEMORY" && ( "$group" == 2 || "$group" == 3 ) ]]; then
        ( cd $T && BROWSER_MEMORY="$ACC_BROWSER_LIGHT_MEMORY" V=$V PAIRS="$pairs" ./run-actions.sh )
      else
        ( cd $T && V=$V PAIRS="$pairs" ./run-actions.sh )
      fi
      record "browser:actions-runner-$group" $?
    }
    if [[ -n "$ACC_BROWSER_LIGHT_MEMORY" ]]; then groups=(2 3 1 4 5 6); else groups=(1 2 3 4 5 6); fi
    for group in $groups; do run_browser_action_group "$group"; done
  fi
  for pair in interactions:9536 cancel-load:9537 load-trace:9538 role-cycle:9539; do n=${pair%%:*}
    pre=; case $n in interactions|cancel-load) pre=actions-preload.js;; esac
    ( cd $T && LIGHT=1 PRELOAD_FILE=$pre TAG=$V-$n SCENARIO=process-$n.json BIDI_PORT=${pair##*:} ./run-forest-render.sh ) &
    echo $! > $G/$V-$n.pid
    if [[ ${BROWSER_SERIAL:-0} == 1 ]]; then
      p=$(cat $G/$V-$n.pid); while kill -0 $p 2>/dev/null; do sleep 10; done
    fi
  done
  for n in interactions cancel-load load-trace role-cycle; do p=$(cat $G/$V-$n.pid); while kill -0 $p 2>/dev/null; do sleep 10; done; done
  for n in panels docs place steps transfer history viewer responsive locale tutorial-recording remove-workshop-machine drop-step place-de remove-workshop-machine-de historyedit world machines-all machines-update machines-import machines-closed-glb machines-metal machines-concrete machines-robotic constraints reconnect edited-roundtrip viewer-copy interactions cancel-load load-trace role-cycle machines cdiag cdiag2 cdiag3 idiag mdiag mexplore open pldiag transferdiag vdiag wu hprobe viewer-close-diagnostic; do
    python3 - "$G/$V-$n-report.json" "$served" "$robotic" "$(cat $G/$V-$n.status 2>/dev/null || echo missing)" <<'EOF'
import json,sys
path,served,robotic,status=sys.argv[1:]
r=json.load(open(path)); run=r["run"]
problems=[]
if status!="0": problems.append(f"runner status {status}")
if not run["passed"]: problems.append("failures: "+" | ".join(run["failures"])[:600])
if run["ranSteps"]!=run["expectedSteps"]: problems.append(f"ran {run['ranSteps']} of {run['expectedSteps']}")
for field, expected, label in (("hubReceipt", served, "hub"), ("roboticReceipt", robotic, "robotic extension")):
    receipt=run.get(field) or {}
    identity=f"{receipt.get('wasmSha256')} {receipt.get('provenanceSha256')}"
    if identity!=expected: problems.append(f"report differs from the verified {label} publication")
if problems: print("\n".join(problems)); sys.exit(1)
EOF
    record "browser:$n" $?
  done
  for component in process process-extension-robotic; do
    expected=$served
    [[ "$component" == process-extension-robotic ]] && expected=$robotic
    actual=$(cd "$R" && "$B" "$T/publish-hub.ts" "$component" --verify --with-provenance 2> "$G/acc-$V-recheck-$component.txt")
    [[ $? -eq 0 && "$actual" == "$expected" ]]
    record "hub:$component:publication-stable" $?
  done
  "$B" "$T/activate-published-process.ts" --verify > "$G/acc-$V-recheck-served-publication.txt" 2>&1
  record "hub:activated-publication-stable" $?
fi

fail=0; while read -r line; do [[ "$line" == *"status=0 "* ]] || fail=1; done < $S
echo "acceptance $V fail=$fail" >> $S; cat $S; exit $fail
