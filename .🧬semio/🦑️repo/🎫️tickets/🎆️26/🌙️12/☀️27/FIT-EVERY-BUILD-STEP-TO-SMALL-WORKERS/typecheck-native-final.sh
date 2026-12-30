#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off SEMIO_REPO_SELF_REINSTALL=off
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsmonitor GIT_CONFIG_VALUE_0=false
# 🏁️ typecheck-native-final.sh small|hub: the open runs of the switch stage, strictly one after the other (one job waiting or running at a time). small: bounded.py on mirrors; hub: whole test files in a real overlay, first in the hub queue (word of the main session). Run from the repository root.
R0="$PWD"; D="$R0/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12"; T="$D/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"; S="$HOME/.local/share/semio/typecheck-native-stage"; G="$T/🗑️generated"
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; TC="$L/🔬️typecheck"; W='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts'
B="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
small() { limit="$1"; shift; python3 -I "$D/☀️27/FAST-LANDINGS-AND-TESTS/bounded.py" --memory="$limit" --minutes=10 -- nice -n 10 "$B" "$@"; }
mirror() { M="$HOME/.local/share/semio/bounded-mirrors/$1"; shift; python3 -I "$T/trial-59-41/trial-mirror.py" "$S" "$M" "$@" || exit 8; }
if [ "$1" = small ]; then
 if [ "$2" != tests ]; then
 mirror typecheck-native-gate "$L/🚉️land/🔬️gates/🟦️.ts"
 sed -i '' 's|^ const launch=typecheckLaunchV1(request.script),.*$|&\n console.error("[started]",launch.executable);|' "$M/$TC/🟦️.ts"
 (cd "$M" && cd "$R0" && small 1024 "$T/typecheck-native-gate.ts" "$M") > "$G/gate.log" 2>&1; echo "[final] gate proof exit $?"
 fi
 mirror typecheck-native-final "$TC/🧪️tests/compiler-output.test.ts" "$TC/⚙️compiler/🧪️tests/🟦️.ts" "$L/🚉️land/🧪️tests/🛤️side-by-side/🟦️.ts"
 cd "$M" || exit 8
 small 1024 test --timeout=120000 "./$TC/🧪️tests/compiler-output.test.ts" > "$G/output.log" 2>&1; echo "[final] compiler output exit $?"
 cp "$M/$TC/🟦️.ts" "$G/typecheck.kept.ts"
 python3 -I -c 'import sys;p=sys.argv[1];t=open(p,encoding="utf8").read();a="child.stdout.on(\"data\",collect(stdout));";assert a in t;t=t.replace(a,"let early=\"\";child.stdout.on(\"data\",chunk=>{early+=chunk;});child.stdout.on(\"end\",()=>stdout.push(Buffer.from(early)));");open(p,"w",encoding="utf8").write(t)' "$M/$TC/🟦️.ts"
 small 1024 test --timeout=120000 -t='chunk border' "./$TC/🧪️tests/compiler-output.test.ts" > "$G/output-red.log" 2>&1; echo "[final] chunk-wise decoding (must be 1) exit $?"
 cp "$G/typecheck.kept.ts" "$M/$TC/🟦️.ts"; rm "$G/typecheck.kept.ts"
 small 1024 test --timeout=600000 "./$TC/⚙️compiler/🧪️tests/🟦️.ts" > "$G/compiler.log" 2>&1; echo "[final] compiler tests exit $?"
 small 768 test --timeout=120000 "./$L/🚉️land/🧪️tests/🛤️side-by-side/🟦️.ts" > "$G/side.log" 2>&1; echo "[final] side by side exit $?"
else
 slot() { HUB_SLOT_FIRST=1 python3 "$D/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" lean-builds nice -n 10 repo --language=en stage test "$S" -- "$@"; }
 slot "$W" > "$G/warden-overlay.log" 2>&1; echo "[final] warden exit $?"
 slot "$L/🚉️land/🧪️tests/⏹️early-stop/🟦️.ts" > "$G/early-stop.log" 2>&1; echo "[final] early stop exit $?"
 slot "$TC/🧪️tests/🟦️.ts" > "$G/typecheck-full.log" 2>&1; echo "[final] typecheck tests exit $?"
fi
