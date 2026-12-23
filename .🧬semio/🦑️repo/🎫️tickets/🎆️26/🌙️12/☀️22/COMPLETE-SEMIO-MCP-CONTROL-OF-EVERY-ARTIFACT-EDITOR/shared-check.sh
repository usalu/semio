#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
T="$D/🗑️generated/shared"
export SEMIO_LANGUAGE=en
n=$1
after=$2
if [ -n "$after" ]; then
  while kill -0 "$after" 2>/dev/null; do sleep 5; done
fi
stage() {
  name=$1
  shift
  date "+round $n-$name started %H:%M:%S" >> "$T/rounds.txt"
  repo cargo --store=shared --configuration=prototype -- check --keep-going --jobs 3 "$@" > "$T/check-$n-$name.log" 2>&1
  code=$?
  date "+round $n-$name ended %H:%M:%S exit $code" >> "$T/rounds.txt"
}
packages() { while read -r crate; do printf -- '-p %s ' "$crate"; done < "$1"; }
stage framework --tests $(packages "$D/crates-framework.txt")
framework=$code
stage plugins --manifest-path "✏️s/Cargo.toml" --lib $(packages "$D/crates-plugins.txt")
plugins=$code
stage hub --manifest-path "🌎️hub/Cargo.toml" --all-targets $(packages "$D/crates-hub.txt")
date "+round $n ended %H:%M:%S exit $framework/$plugins/$code" >> "$T/rounds.txt"
[ "$framework" = 0 ] && [ "$plugins" = 0 ] && [ "$code" = 0 ]
