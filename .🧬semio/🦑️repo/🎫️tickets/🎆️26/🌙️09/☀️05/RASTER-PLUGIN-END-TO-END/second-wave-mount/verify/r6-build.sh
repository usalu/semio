#!/usr/bin/env bash
# Build and tests of the oversized-edit refusal in /private/tmp/r6, queued behind the second-wave check.
cd /Users/ueli/Documents/semio || exit 2
waiting() {
  repo capacity status --json 2>/dev/null | python3 -c '
import json,sys,subprocess
text=sys.stdin.read()
data=json.loads(text[text.index("{"):])
data=data.get("data",data)
def raster(pid):
    while pid>1:
        row=subprocess.run(["ps","-o","ppid=,command=","-p",str(pid)],capture_output=True,text=True,errors="replace").stdout.strip()
        if not row: return False
        parent,command=row.split(None,1)
        if "check-raster-crates.sh" in command or "playground" in command: return True
        pid=int(parent)
    return False
print(sum(1 for q in data["queue"] if q.get("reason") in ("memory","queue-order") and raster(int(q["pid"]))))'
}
while ps -axo command= | grep -v grep | grep -qE "verify/r8-check.sh|queue-check.sh second-wave"; do sleep 60; done
while [ "$(waiting)" != 0 ]; do sleep 60; done
out="$(dirname "$0")/../../🗑️generated"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
run() {
  name=$1; verb=$2; shift 2
  repo capacity run --memory=1280 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- "$verb" "$@" > "$out/$name.txt" 2>&1
  echo "$name rc=$?"
  grep -a -E -A8 '^error(\[E|: )' "$out/$name.txt" | cut -c1-240 | head -80
  grep -a -E '^test .*FAILED|^test result' "$out/$name.txt" | head -40
}
M=/private/tmp/r6/Cargo.toml
run r6-check check --all-targets --keep-going --manifest-path "$M" -p semio-os-store-sync -p semio-os-store-sync-native -p semio-renderer-wgpu-shell-vocab -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-shell-window-actions
run r6-wasm check --target wasm32-unknown-unknown --manifest-path "$M" -p semio-os-store-sync-wasm
run r6-test test --no-fail-fast --lib --manifest-path "$M" -p semio-os-store-sync -p semio-os-store-sync-tests-1 -p semio-renderer-wgpu-shell-tests-docs-2
