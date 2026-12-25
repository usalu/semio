#!/bin/sh
# 🚀️ Compiles the Flow component and its nine extensions optimised for wasm32-wasip2 inside the frozen copy, one workspace after the other; a finished one is kept: copy-release.sh [name]...
here=$(cd "$(dirname "$0")" && pwd -P); APP=${APP:-/private/tmp/claude-501/flowapp}; cd "$APP" || exit 2
for name in $(env | sed -n 's/^\(SEMIO_[A-Z0-9_]*\)=.*/\1/p;s/^\(CARGO_[A-Z0-9_]*\)=.*/\1/p'); do unset "$name"; done
export SEMIO_WORKSPACE_ROOT="$APP" SEMIO_LANGUAGE=en SEMIO_OWNER_POOL=off SEMIO_REMOTE_CACHE_UPLOAD=false
build(){
  log="$here/🗑️generated/site/release-$1.log"; grep -aq '^EXIT 0 ' "$log" 2>/dev/null && return 0; package=$3
  echo "START $(date '+%H:%M:%S')" > "$log"
  repo cargo --store=shared --configuration=release --offload=never --language=en -- update --workspace --offline --manifest-path "$2" >> "$log" 2>&1
  for round in 1 2 3 4 5 6 7 8; do
    repo cargo --store=shared --configuration=release --parallelism=1 --offload=never --language=en -- build --target wasm32-wasip2 --manifest-path "$2" -p "$package" >> "$log" 2>&1; code=$?
    [ $code = 75 ] || break; sleep 20
  done
  echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"; echo "$1 $code $(date '+%H:%M:%S')"
}
x="✏️s/🔌️plugins/🌊️flow/🧩️extensions"
[ $# -gt 0 ] || set -- flow list logic math primitive text dictionary draw bim brep
for n in "$@"; do
  case $n in
    flow) build flow 🌎️hub/Cargo.toml semio-hub-flow-component;;
    *) d=$(find "$x" -maxdepth 1 -type d -name "*$n" | head -1); m=$(find "$d/🧩️component" -name Cargo.toml -not -path '*/target/*' | head -1); build "$n" "$d/Cargo.toml" "$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$m" | head -1)";;
  esac
done
