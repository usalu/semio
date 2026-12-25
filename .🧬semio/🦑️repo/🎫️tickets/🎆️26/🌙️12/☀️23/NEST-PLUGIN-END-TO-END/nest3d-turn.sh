#!/bin/sh
# 🧊️ One lock turn for nest3d on the locks of nest-locked.sh: builds every test binary of the 3D workspace, checks wasm32-wasip2; the hub lock takes the nest3d members first. Run the binaries afterwards, outside the lock. Usage (repo root): sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"
shared="$ticket/../../../🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock"
[ -n "$NEST_LOCKED" ] || NEST_LOCKED=1 exec /usr/bin/lockf -k "$ticket/nest-turn.lock" /usr/bin/lockf -k "$shared" sh "$0" "$@"
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_OFFLOAD=never
manifest="$PWD/✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/Cargo.toml"
run() {
  log="$ticket/🗑️generated/$1.log"; shift
  repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- "$@" >"$log" 2>&1
  rc=$?
  echo "$log exit=$rc errors=$(grep -cE '^error' "$log")"
  return $rc
}
run nest3d-hub-lock update --workspace --manifest-path "$PWD/🌎️hub/Cargo.toml"
run nest3d build --tests --keep-going --workspace --message-format=json-render-diagnostics --manifest-path "$manifest" || exit 1
run nest3d-wasm check --keep-going --workspace --target wasm32-wasip2 --manifest-path "$manifest"
