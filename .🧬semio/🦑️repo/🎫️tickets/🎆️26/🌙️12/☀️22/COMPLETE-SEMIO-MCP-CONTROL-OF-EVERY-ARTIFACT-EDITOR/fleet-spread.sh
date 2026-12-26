#!/bin/bash
# 🪭️ Spreads round 13 over the machines that serve, one request per machine: bash fleet-spread.sh <digest>. Waits until a machine serves and gives out Cargo, ends the single offer of fleet-one.sh unless it runs, then offers bim, architect with forms and trinity, puzzle with the five green ones and preview-turns-next3, afterwards the guest crates, preview tests, playbook-procedural and the hub server.
T="$(cd "$(dirname "$0")" && pwd)"; S="$1"; G="$T/🗑️generated/fleet"; H=🌎️hub; A=wasm32-wasip2; export FLEET_PAUSE=5
serving() { python3 - <<'P'
import json, time
count = 0
for number in (2, 7, 11, 15, 16, 17, 18, 20, 21, 22):
    base = f"/Volumes/semio-store/v1/origins/g1-m{number:02}/"
    try:
        serving, state = json.load(open(base + "serving.json")), json.load(open(base + "ready.json"))
    except (OSError, ValueError):
        continue
    count += (serving.get("verdict") or {}).get("serves") is True and time.time() * 1000 - serving["updatedMs"] < 90_000 and "cargo" not in ((state.get("degraded") or {}).get("capabilitiesWithheld") or [])
print(count)
P
}
runs() { tail -n 6 "$G/crates-$1.log" 2>/dev/null | grep -aq 'running on' || [ -s ".cache/f/remote-operations/day/crates-$1/cargo.log" ]; }
until [ "$(serving)" -ge 1 ]; do sleep 5; done; echo "a machine serves $(date +%T)"
for p in $(pgrep -f 'fleet-one.sh'); do ps -o command= -ww -p "$p" | grep -q '^bash .*fleet-one.sh' && kill "$p"; done
if ! runs r13-hub; then for k in 'fleet-crates.sh r13-hub ' 'crates-r13-hub.log'; do for p in $(pgrep -f "$k"); do ps -o command= -ww -p "$p" | grep -qE '^bash .*fleet-crates.sh r13-hub |Python.*fleet-try.py' && kill "$p"; done; done; sleep 2; fresh=1; fi
c() { printf "semio-hub-%s-component," "$@" | sed 's/,$//'; }
rm -f "$G"/crates-r13-{three,green}.log
[ -z "$fresh" ] || WORKERS="g1-m21 g1-m22 g1-m20 g1-m17 g1-m11 g1-m15 g1-m16 g1-m02 g1-m18 g1-m07" bash "$T/fleet-crates.sh" r13-hub $H $A "$(c bim)" "$S" &
sleep 5; export FLEET_AFTER="$G/crates-r13-hub.log"; WORKERS="g1-m21 g1-m22 g1-m20 g1-m17 g1-m11 g1-m15 g1-m02 g1-m16 g1-m18 g1-m07" bash "$T/fleet-crates.sh" r13-three $H $A "$(c architect forms trinity),semio-s-artifact-trinity-rewriting-editor" "$S" &
sleep 4; WORKERS="g1-m20 g1-m22 g1-m16 g1-m21 g1-m17 g1-m15 g1-m11 g1-m02 g1-m16 g1-m18 g1-m07" bash "$T/fleet-crates.sh" r13-green $H $A "$(c puzzle note cad stdio-cad remodel lowpoly),semio-s-artifact-cad-cad-editor,semio-s-artifact-lowpoly-lowpoly-editor,semio-s-artifact-remodel-remodeling-editor" "$S" &
until runs r13-hub && runs r13-three && runs r13-green; do sleep 5; done
export WORKERS="g1-m21 g1-m22 g1-m20 g1-m17 g1-m11 g1-m02 g1-m15 g1-m16 g1-m11 g1-m07 g1-m18"
bash "$T/fleet-crates.sh" r14-guest . native semio-plugin,semio-plugin-instance-app,semio-plugin-runtime-ops,semio-plugin-instance-render,semio-os-mcp "$S"
TESTS=1 bash "$T/fleet-crates.sh" r14-tests . native semio-plugin-tests-12-2 "$S"
bash "$T/fleet-crates.sh" r13-d ✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural $A semio-s-plugin-playbook-procedural-component "$S"
bash "$T/fleet-crates.sh" r13-server $H native semio-hub,semio-hub-pair-blob-routes,semio-hub-session-routes "$S"
wait
