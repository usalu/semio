#!/bin/sh
# 🧊️ Compiles component crates for wasm32-wasip2 inside the frozen copy: copy-build.sh <log-name> <Cargo.toml relative to the copy> <package>...
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/flowapp}; cd "$APP" || exit 2
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_REMOTE_CACHE_UPLOAD=false
log="$here/🗑️generated/components/$1.log"; manifest=$2; shift 2; echo "START $(date '+%H:%M:%S')" > "$log"
packages=$(printf -- '-p %s ' "$@")
repo cargo --store=shared --configuration=prototype --offload=never --language=en -- update --workspace --offline --manifest-path "$manifest" >> "$log" 2>&1
repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- build --keep-going --target wasm32-wasip2 --manifest-path "$manifest" $packages >> "$log" 2>&1
echo "EXIT $? $(date '+%H:%M:%S')" >> "$log"
