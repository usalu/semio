#!/bin/bash
# ➡️ The open plugins after bim: bash fleet-next.sh. Takes one fresh copy of live-next with trinity, which has the first claim; puzzle with the five green ones and playbook-procedural stand beside it on other machines, the guest crates, preview tests and hub server follow.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/fleet"; H=🌎️hub; A=wasm32-wasip2; export FLEET_PAUSE=4 WORKERS="g1-m16 g1-m02 g1-m21 g1-m20 g1-m22 g1-m17 g1-m15 g1-m11 g1-m18 g1-m07"
c() { printf "semio-hub-%s-component," "$@" | sed 's/,$//'; }
runs() { tail -n 6 "$G/crates-$1.log" 2>/dev/null | grep -aq 'running on' || [ -s ".cache/f/remote-operations/day/crates-$1/cargo.log" ]; }
rm -f "$G"/crates-r14-{trinity,puzzle,playbook}.log
until head -1 "$T/report-live-tree.md" | grep -q 'live-next: free' && python3 "$T/fleet-twice.py" live-next >/dev/null; do sleep 4; done
bash "$T/fleet-crates.sh" r14-trinity $H $A "$(c trinity),semio-s-artifact-trinity-rewriting-editor" & first=$!
until S=$(grep -m1 -aoE 'source: sent.*--source=[0-9a-f]{64}' "$G/crates-r14-trinity.log" 2>/dev/null | grep -oE '[0-9a-f]{64}$') && [ -n "$S" ]; do kill -0 $first 2>/dev/null || exit 1; sleep 3; done; echo "$S" > "$G/r14.digest"
export FLEET_AFTER="$G/crates-r14-trinity.log"
bash "$T/fleet-crates.sh" r14-puzzle $H $A "$(c puzzle note cad stdio-cad remodel lowpoly),semio-s-artifact-cad-cad-editor,semio-s-artifact-lowpoly-lowpoly-editor,semio-s-artifact-remodel-remodeling-editor" "$S" &
sleep 3; bash "$T/fleet-crates.sh" r14-playbook ✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural $A semio-s-plugin-playbook-procedural-component "$S" &
until runs r14-trinity && runs r14-puzzle && runs r14-playbook; do sleep 5; done
bash "$T/fleet-crates.sh" r14-guest . native semio-plugin,semio-plugin-instance-app,semio-plugin-runtime-ops,semio-plugin-instance-render,semio-os-mcp "$S"
TESTS=1 bash "$T/fleet-crates.sh" r14-tests . native semio-plugin-tests-12-2 "$S"
bash "$T/fleet-crates.sh" r14-server $H native semio-hub,semio-hub-pair-blob-routes,semio-hub-session-routes "$S"
wait
