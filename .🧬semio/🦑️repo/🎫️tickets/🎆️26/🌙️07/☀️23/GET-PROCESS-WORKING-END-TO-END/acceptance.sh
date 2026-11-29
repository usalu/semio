#!/bin/zsh
# ✅️ Reproducible acceptance of the Process plugin: TS target + typecheck, every Rust workspace's tests (incl. descriptor freshness), optional hub wasm rebuild + publish (ACC_BUILD=1), and all browser scenarios against the published hub.
# Each underlying command's own exit status is recorded in $G/acc-$V-status.txt (no output filter sits between a command and its status); the script exits non-zero when any check fails or is missing.
# Usage: V=<tag> [ACC_BUILD=1] [ACC_ONLY="ts rust hub browser"] ./acceptance.sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; G=$T/🗑️generated; R=/Users/ueli/Documents/semio
BUN_DIR=$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f
export PATH="$BUN_DIR:$PATH" SEMIO_LANGUAGE=en
V=${V:-acc}; S=$G/acc-$V-status.txt; mkdir -p $G; : > $S
ONLY=${ACC_ONLY:-"ts rust hub browser"}
record() { echo "$1 status=$2 $(date +%T)" >> $S; }
want() { [[ " $ONLY " == *" $1 "* ]]; }

P=$R/✏️s/🔌️plugins/🏭️process
X=$P/🗿️artifacts/🧊️process3d
H=$R/🌎️hub/🧩️compositions/🏭️process
D=$R/🌎️hub/🧩️compositions/🎪️demonstrator
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/native-tests/target CARGO_BUILD_BUILD_DIR=$G/native-tests/build CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off

cargo_step() { # name dir args...
  local name=$1 dir=$2; shift 2
  local log=$G/acc-$V-rust-$name.txt
  ( cd "$dir" && repo capacity run --memory=${ACC_MEMORY:-4096} --cpu=2 -- $HOME/.cargo/bin/cargo test -j 2 --no-fail-fast "$@" ) > $log 2>&1
  record "rust:$name" $?
}

if want ts; then
  ( cd $R && repo run @semio-tech/process-js:test ) > $G/acc-$V-ts-process-js.txt 2>&1; record "ts:process-js:test" $?
  ( cd $R && repo typecheck -- "$P/🧪️tests/🔬️typescript-package-commands/🟦️.ts" "$P/🧪️tests/🧭️dev-route/🟦️.ts" "$P/🧪️tests/🔬️bridge-hub-fixtures/🟦️.ts" "$P/🏭️bridge/📜️script.ts" "$P/📦️packages/🟦️typescript/📜️script.ts" ) > $G/acc-$V-ts-typecheck.txt 2>&1; record "ts:typecheck" $?
fi

if want rust; then
  cargo_step bridge "$P/🏭️bridge" --workspace
  for e in metal:🔩️metal wood:🪵️wood robotic:🤖️robotic concrete:🧱️concrete; do cargo_step "ext-${e%%:*}" "$P/🧩️extensions/${e#*:}" --workspace; done
  cargo_step process3d "$X" --workspace
  cargo_step hub "$H/📦️packages/🦀️rust" -p semio-hub-process -p semio-hub-process-viewer-app -p semio-hub-process-editor-app
  cargo_step hub-descriptor "$H/🧩️component/📦️packages/🦀️rust" descriptor_is_fresh
  cargo_step demonstrator-descriptor "$D/🧩️component/📦️packages/🦀️rust" descriptor_is_fresh
fi

if want hub; then
  if [ -n "$ACC_BUILD" ]; then
    rm -f $G/hub-build.done; ( cd $T && HUB_CPU=${HUB_CPU:-4} HUB_ATTEMPTS=3 ./hub-build.sh ); s=$(sed -n 's/^exit //p' $G/hub-build.done 2>/dev/null); record "hub:build" ${s:-missing}
    ( cd $R && $BUN_DIR/bun $T/publish-hub.ts ) > $G/acc-$V-publish.txt 2>&1; record "hub:publish" $?
  fi
  built=$(shasum -a 256 $G/native/target/wasm32-wasip2/wasm-prototype/semio_hub_process_component.wasm | cut -d' ' -f1)
  served=$(python3 -c "import json;print(json.load(open('$R/.cache/b/p/m/browser/prototype/modules/🏭️process/🧾️component.json'))['wasmSha256'])")
  [ "$built" = "$served" ]; record "hub:served-is-built built=${built:0:12} served=${served:0:12}" $?
  curl -sf -o /dev/null http://127.0.0.1:6022/; record "hub:dev-server-6022" $?
fi

if want browser; then
  ( cd $T && V=$V PAIRS="panels:9533 docs:9534 place:9535" ./run-actions.sh ); record "browser:actions-runner-1" $?
  ( cd $T && V=$V PAIRS="steps:9533 transfer:9534 history:9535 viewer:9536" ./run-actions.sh ); record "browser:actions-runner-2" $?
  ( cd $T && V=$V PAIRS="historyedit:9533 world:9534 machines-all:9535 machines-update:9536" ./run-actions.sh ); record "browser:actions-runner-3" $?
  ( cd $T && V=$V PAIRS="machines-import:9533 machines-metal:9534 machines-concrete:9535 machines-robotic:9536" ./run-actions.sh ); record "browser:actions-runner-4" $?
  for pair in interactions:9536 cancel-load:9537 load-trace:9538 role-cycle:9539; do n=${pair%%:*}
    ( cd $T && LIGHT=1 TAG=$V-$n SCENARIO=process-$n.json BIDI_PORT=${pair##*:} ./run-forest-render.sh ) &
    echo $! > $G/$V-$n.pid
  done
  for n in interactions cancel-load load-trace role-cycle; do p=$(cat $G/$V-$n.pid); while kill -0 $p 2>/dev/null; do sleep 10; done; done
  served=$(python3 -c "import json;print(json.load(open('$R/.cache/b/p/m/browser/prototype/modules/🏭️process/🧾️component.json'))['wasmSha256'])")
  for n in panels docs place steps transfer history viewer historyedit world machines-all machines-update machines-import machines-metal machines-concrete machines-robotic interactions cancel-load load-trace role-cycle; do
    python3 - "$G/$V-$n-report.json" "$served" "$(cat $G/$V-$n.status 2>/dev/null || echo missing)" <<'EOF'
import json,sys
path,served,status=sys.argv[1:]
r=json.load(open(path)); run=r["run"]
problems=[]
if status!="0": problems.append(f"runner status {status}")
if not run["passed"]: problems.append("failures: "+" | ".join(run["failures"])[:600])
if run["ranSteps"]!=run["expectedSteps"]: problems.append(f"ran {run['ranSteps']} of {run['expectedSteps']}")
if (run.get("hubReceipt") or {}).get("wasmSha256")!=served: problems.append("report was not produced against the served hub")
if problems: print("\n".join(problems)); sys.exit(1)
EOF
    record "browser:$n" $?
  done
fi

fail=0; while read -r line; do [[ "$line" == *"status=0 "* ]] || fail=1; done < $S
echo "acceptance $V fail=$fail" >> $S; cat $S; exit $fail
