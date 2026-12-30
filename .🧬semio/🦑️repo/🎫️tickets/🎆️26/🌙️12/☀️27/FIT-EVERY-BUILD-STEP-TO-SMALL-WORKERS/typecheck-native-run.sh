#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
export SEMIO_REPO_SELF_REINSTALL=off
# Type check and all test files of the switch stage; run from the repository root. A red type check does not skip the tests; the exit code is that of the first failure.
exec > /private/tmp/claude-501/s/790779856170/scratchpad/switch-run.log 2>&1
S="$HOME/.local/share/semio/typecheck-native-stage"
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
T="$L/🔬️typecheck"
R="$L/🌐️remote-execution"
P='🧰️framework/🔨️modules/🏃️process'
E='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests'
# The switch stage rests on b7-source-stage, and an overlay is live plus ONE stage: the files of check-b7-2-lean-stage (5a8 and b7) that the
# switch stage does not hold are lent to it for this run and taken back on every exit.
merge() {
python3 -I - "$1" "$S" "$HOME/.local/share/semio/check-b7-2-lean-stage" <<'PY'
import hashlib,json,os,shutil,sys
step,stage,donor=sys.argv[1:]
saved=stage+"/stage.json.before-run"
if step=="lend":
    if os.path.exists(saved): sys.exit("an earlier run did not give the lent files back: "+saved)
    shutil.copy(stage+"/stage.json",saved)
    mine,other=json.load(open(stage+"/stage.json")),json.load(open(donor+"/stage.json"))
    # a donor copy of a file that changed in the live tree since would undo that landing in the overlay: live stays
    def live(path):
        return hashlib.sha256(open(path,"rb").read()).hexdigest() if os.path.isfile(path) else None
    lent=[path for path in other["bases"] if path not in mine["bases"] and live(path)==other["bases"][path]]
    for path in other["bases"]:
        if path not in mine["bases"] and path not in lent: print("[switch-run] not lent, the live tree moved:",path)
    for path in lent:
        mine["bases"][path]=other["bases"][path]
        if os.path.isfile(donor+"/tree/"+path):
            os.makedirs(os.path.dirname(stage+"/tree/"+path),exist_ok=True)
            shutil.copy(donor+"/tree/"+path,stage+"/tree/"+path)
    mine["deletes"]=sorted(set(mine.get("deletes",[]))|set(other.get("deletes",[])))
    json.dump(mine,open(stage+"/stage.json","w"),ensure_ascii=False,indent=2)
    print("[switch-run] lent",len(lent),"files of",os.path.basename(donor))
elif os.path.exists(saved):
    held=json.load(open(saved))["bases"]
    for path in json.load(open(stage+"/stage.json"))["bases"]:
        if path not in held and os.path.isfile(stage+"/tree/"+path):
            os.remove(stage+"/tree/"+path)
            try: os.removedirs(os.path.dirname(stage+"/tree/"+path))
            except OSError: pass
    os.replace(saved,stage+"/stage.json")
    print("[switch-run] lent files taken back")
PY
}
OWN=$(python3 -I -c 'import json,sys;print("\n".join(p for p in json.load(open(sys.argv[1]+"/stage.json"))["bases"] if p.endswith((".ts",".tsx",".mts"))))' "$S")
quiet() { while [ -e "$HOME/.local/share/semio/hub-slots/quiet" ]; do sleep 10; done; }
quiet
C="$HOME/.local/share/semio/typecheck-native-clean-copy"
rm -rf "$C" && cp -R "$S" "$C" || exit 2
# the tests that are expected to be red without this stage, on 5a8 and b7 alone: the base of the comparison
repo stage test "$HOME/.local/share/semio/check-b7-2-lean-stage" --language=en -- \
 "$T/🧪️tests/🟦️.ts" "$R/🧪️tests/🧮️need-placement/🟦️.ts" "$R/🧪️tests/🎟️lease/🟦️.ts" "$R/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts" \
 "$P/🧰️tools/🧪️tests/📖️registry/🟦️.ts" "$P/🧰️tools/🧪️tests/🔎️resolve/🟦️.ts" "$E/🟦️.ts"
echo "[switch-run] base tests exit $?"
restored() { merge take-back; if ! diff -rq "$C/tree" "$S/tree" >/dev/null || ! cmp -s "$C/stage.json" "$S/stage.json"; then echo "[switch-run] STAGE DIFFERS from $C"; else echo "[switch-run] stage as before the run"; fi; }
merge lend || exit 2
trap restored EXIT
trap 'exit 130' INT TERM HUP
old=$IFS; IFS='
'
repo stage typecheck "$S" --language=en -- $OWN
first=$?
IFS=$old
echo "[switch-run] stage typecheck exit $first"
quiet
repo stage test "$S" --language=en -- \
 "$T/⚙️compiler/🧪️tests/🟦️.ts" "$T/🛂️capacity/🧪️tests/🟦️.test.ts" "$T/🔏️configuration/🧪️tests/🟦️.ts" "$T/🧪️tests/🟦️.ts" "$T/🏃️local/🧪️tests/🟦️.ts" \
 "$L/🛰️fleet-run/🧪️tests/🟦️.ts" "$L/📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts" \
 "$R/🚀️offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts" "$R/🧪️tests/🧮️need-admission/🟦️.ts" "$R/🧪️tests/🧮️need-placement/🟦️.ts" "$R/🧪️tests/🎟️lease/🟦️.ts" "$R/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts" \
 "$P/🧰️tools/🧪️tests/📖️registry/🟦️.ts" "$P/🧰️tools/🧪️tests/🔎️resolve/🟦️.ts" \
 "$P/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🏎️match/🟦️.test.ts" "$P/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts" \
 "$E/🟦️.ts" "$E/typescript-memory.test.ts"
tests=$?
echo "[switch-run] stage test exit $tests"
[ "$first" -ne 0 ] && exit "$first"
exit "$tests"
