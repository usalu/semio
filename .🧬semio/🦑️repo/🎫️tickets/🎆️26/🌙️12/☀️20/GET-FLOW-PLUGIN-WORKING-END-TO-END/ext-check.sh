#!/bin/sh
# 🧪️ Checks extension crates with their tests in one run, lock refreshed right before: ext-check.sh <log-name> <package>...
here=$(cd "$(dirname "$0")" && pwd -P); cd /Users/ueli/Documents/semio || exit 2; export SEMIO_REMOTE_CACHE_UPLOAD=false
log="$here/🗑️generated/rust-local/$1.log"; shift; manifest="$here/ext-harness/Cargo.toml"; echo "START $(date '+%H:%M:%S')" > "$log"
for attempt in 1 2 3; do
  repo cargo --store=shared --configuration=prototype --offload=never --language=en -- update --workspace --offline --manifest-path "$manifest" >> "$log" 2>&1
  repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- check --tests --keep-going --manifest-path "$manifest" $(printf -- '-p %s ' "$@") >> "$log" 2>&1
  code=$?; tail -40 "$log" | grep -q "because --locked was passed" || break
done
echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"
