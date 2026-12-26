#!/bin/sh
# 📥️ The laws of the path a host input takes into the guest, run first when a set refuses its input: decode turns and input loop
# (actor-input), byte round trips (guest contract, host poll events), reactor exchange (plugin tests-12). Inside the held turn.
# Logs: 🗑️generated/integration/inbound-<part>.log; ends INBOUND-GREEN or INBOUND-RED <parts>.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/integration"; red=""
run() {
  part="$1"; shift
  NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline --no-fail-fast "$@" >"$O/inbound-$part.log" 2>&1 || red="$red $part"
  echo "== $part"; grep -E "^test result|^test .* FAILED|panicked at|^error" "$O/inbound-$part.log" | grep -v "ok\. 0 passed" | head -30
}
manifest="$(cd .cache/native-mcp/src && grep -rl --include=Cargo.toml '^name = "semio-plugin-actor-input"' 🧰️framework | head -1)"
[ "$1" = rest ] || run actor-input --manifest-path "$manifest"
run events -p semio-plugin-host-poll-events -p semio-plugin-guest-contract
run exchange -p semio-plugin-tests-12 -p semio-plugin-tests-12-2
[ -z "$red" ] && echo INBOUND-GREEN || echo "INBOUND-RED$red"
