#!/bin/sh
# 🔎️ Probes which workers run a native `repo` that knows the `cargo build` route: a build of a package that does not exist is refused by an old binary with "Unknown or repeated repository Cargo launch option: build" and by a current one by cargo itself.
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated/nested"; mkdir -p "$G/probe"
cd /Users/ueli/Documents/semio || exit 1
for w in "$@"; do
  env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo fleet run --on="$w" --seconds=300 cargo build --configuration=prototype --target=wasm32-wasip2 --packages=semio-native-probe-absent --output="$G/probe/out-$w" "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal" > "$G/probe/$w.log" 2>&1
  printf '%s exit %s | %s\n' "$w" "$?" "$(grep -v '^Run ' "$G/probe/$w.log" | tail -2 | tr '\n' ' ' | cut -c1-260)"
done
