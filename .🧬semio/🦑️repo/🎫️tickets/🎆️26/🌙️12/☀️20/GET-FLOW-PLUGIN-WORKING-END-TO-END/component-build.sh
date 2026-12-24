#!/bin/sh
# 🧩️ Compiles component crates for wasm32-wasip2, refreshing the lock file right before the build: component-build.sh <log-name> <Cargo.toml> <package>...
here=$(cd "$(dirname "$0")" && pwd); cd /Users/ueli/Documents/semio || exit 2; export SEMIO_REMOTE_CACHE_UPLOAD=false
log="$here/🗑️generated/components/$1.log"; manifest=$2; shift 2; mkdir -p "$(dirname "$log")"; echo "START $(date '+%H:%M:%S')" > "$log"
packages=$(printf -- '-p %s ' "$@")
for attempt in 1 2 3; do
  repo cargo --store=shared --configuration=prototype --offload=never --language=en -- update --workspace --offline --manifest-path "$manifest" >> "$log" 2>&1
  repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- build --keep-going --target wasm32-wasip2 --manifest-path "$manifest" $packages >> "$log" 2>&1
  code=$?
  tail -40 "$log" | grep -q "because --locked was passed" || break
done
echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"
