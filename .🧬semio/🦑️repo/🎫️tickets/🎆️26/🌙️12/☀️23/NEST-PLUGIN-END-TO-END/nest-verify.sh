#!/bin/sh
# 🧪️ One lock turn for nest: builds every test binary of the 2D and 3D workspaces, and the one of the tool-run operations, then runs them without the lock. Usage (repo root): sh <this file> ["◻️2d 🧊️3d"]
ticket="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$ticket/../../../../../../.." && pwd)"
shared="$ticket/../../../🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock"
out="$ticket/🗑️generated"
spaces="${1:-◻️2d 🧊️3d}"
cd "$root" || exit 2
if [ -z "$NEST_LOCKED" ]; then
  NEST_LOCKED=1 /usr/bin/lockf -k "$ticket/nest-turn.lock" /usr/bin/lockf -k "$shared" sh "$0" "$spaces" || echo "a build failed; running what was built"
  export RUST_MIN_STACK=67108864 PATH="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
  for space in $spaces operations; do
    grep -oE '"executable":"[^"]*(nest|tool_run_operations)[^"]*"' "$out/verify-$space.log" | sed 's/^"executable":"//;s/"$//' | sort -u | while read -r binary; do
      echo "== ${binary##*/}"
      "$binary" 2>&1
      echo "status $?"
    done > "$out/verify-$space-run.log"
    echo "$space: $(grep -c '^status 0' "$out/verify-$space-run.log") binaries passed, $(grep '^status' "$out/verify-$space-run.log" | grep -vc 'status 0') failed"
    grep -E '^test .* FAILED|^test result: FAILED' "$out/verify-$space-run.log"
  done
  exit 0
fi
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_OFFLOAD=never
failed=0
/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun "$ticket/nest-schema-index.mjs" || exit 1
for space in $spaces; do
  repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- build --tests --keep-going --workspace --message-format=json-render-diagnostics --manifest-path "$root/✏️s/🔌️plugins/🪺️nest/🗿️artifacts/$space/Cargo.toml" > "$out/verify-$space.log" 2>&1
  code=$?
  [ $code = 0 ] || failed=1
  echo "$space build exit $code, $(grep -cE '^error' "$out/verify-$space.log") errors"
done
repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- build --tests --message-format=json-render-diagnostics -p semio-plugin-tool-run-operations --manifest-path "$root/Cargo.toml" > "$out/verify-operations.log" 2>&1
code=$?
[ $code = 0 ] || failed=1
echo "operations build exit $code, $(grep -cE '^error' "$out/verify-operations.log") errors"
exit $failed
