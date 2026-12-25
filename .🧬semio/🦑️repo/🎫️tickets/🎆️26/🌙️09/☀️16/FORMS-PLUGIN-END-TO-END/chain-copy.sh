#!/bin/sh
# ⛓️ Installs the dependencies of the frozen copy, then compiles the Forms component there; a refusal for lack of memory is tried again: chain-copy.sh <log-name> [prototype|release]
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/formsapp}; log="$here/🗑️generated/rust/ensure.log"
until (cd "$APP" && for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done; export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_REMOTE_CACHE_UPLOAD=false; repo dependencies ensure --language=en) > "$log" 2>&1; do
  code=$?; [ $code = 75 ] || { echo "ensure $code"; grep -v '^\[capacity\]\|activity' "$log" | tail -5 | cut -c1-400; exit $code; }; sleep 5
done
echo "ensure done $(date '+%H:%M:%S')"; sh "$here/copy-sync.sh" >/dev/null
for round in 1 2 3 4 5 6 7 8; do JOBS=${JOBS:-1} sh "$here/copy-build.sh" "$1" build "${2:-prototype}" '🌎️hub/Cargo.toml' --target wasm32-wasip2 -p semio-hub-forms-component; code=$?; [ $code = 75 ] || break; done
grep -a '^EXIT' "$here/🗑️generated/rust/$1.log"; grep -av '^\[capacity\]' "$here/🗑️generated/rust/$1.log" | tail -4 | cut -c1-300; python3 "$here/errors.py" "$here/🗑️generated/rust/$1.log" 9 50
