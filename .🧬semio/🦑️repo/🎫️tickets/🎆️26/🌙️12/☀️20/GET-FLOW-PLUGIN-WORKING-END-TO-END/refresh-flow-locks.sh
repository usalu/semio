#!/bin/sh
# 🔒️ Refreshes the hub, framework, root and nine flow extension locks offline: refresh-flow-locks.sh <log directory>
here=$(cd "$(dirname "$0")" && pwd); APP=${APP:-/private/tmp/claude-501/flowapp}; out=$1; mkdir -p "$out"; index=0
for manifest in "$APP/🌎️hub/Cargo.toml" "$APP/🧰️framework/Cargo.toml" "$APP/Cargo.toml" "$APP"/✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/Cargo.toml; do
  index=$((index + 1))
  sh "$here/copy-run.sh" cargo --store=shared --configuration=release --offload=never --language=en -- update --workspace --offline --manifest-path "$manifest" > "$out/$index.log" 2>&1
  echo "$index $? $manifest"
done
