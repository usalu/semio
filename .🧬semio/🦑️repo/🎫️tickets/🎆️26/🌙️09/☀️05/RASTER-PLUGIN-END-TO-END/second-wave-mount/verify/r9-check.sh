#!/usr/bin/env bash
# Compile check of the live oversized-edit Rust lines in /private/tmp/r8: host packages, then causal, then the wasm actor.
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
while [ "$(waiting)" != 0 ]; do sleep 60; done
out="$(dirname "$0")/../../🗑️generated"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
run() {
  name=$1; shift
  repo capacity run --memory=1536 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --keep-going "$@" > "$out/$name.txt" 2>&1
  echo "$name rc=$?"
  grep -a -E -A8 '^error(\[E|: )' "$out/$name.txt" | cut -c1-240 | head -80
}
R=/private/tmp/r8
run r8-host --all-targets --manifest-path "$R/Cargo.toml" -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-mcp -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-shell-vocab -p semio-renderer-wgpu-shell-tests-docs-2
run r8-causal --all-targets --manifest-path "$R/🧰️framework/Cargo.toml" -p semio-framework-replication-causal
run r8-wasm --target wasm32-unknown-unknown --manifest-path "$R/Cargo.toml" -p semio-os-store-sync-wasm
while ps -axo command= | grep -v grep | grep -q "verify/r8-check.sh"; do sleep 30; done
out="$(dirname "$0")/../../🗑️generated"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
repo capacity run --memory=1536 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --keep-going --all-targets --manifest-path /private/tmp/r9/Cargo.toml -p semio-os-store-sync-native > "$out/r9-write-archive.txt" 2>&1
echo "r9 rc=$?"
grep -a -E -A8 '^error(\[E|: )' "$out/r9-write-archive.txt" | cut -c1-240 | head -80
