#!/bin/sh
# ⚖️ Builds and runs every law of set 2 from the build copy, inside one held turn: the named laws of set-2-laws.json by filter, the
# interpreter's two crates whole, and the crates outside the workspace through --manifest-path. sh run-laws.sh [named|whole|outside …]
# Logs: 🗑️generated/integration/laws-<part>.log; the last lines say LAWS-GREEN or LAWS-RED <parts>.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/integration"; red=""
filters="$(python3 -c 'import json,sys;print(" ".join(json.load(open(sys.argv[1],encoding="utf-8"))))' "$T/set-2-laws.json")"
run() {
  part="$1"; shift
  NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline --no-fail-fast "$@" >"$O/laws-$part.log" 2>&1 || red="$red $part"
}
outside() {
  manifest="$(cd .cache/native-mcp/src && grep -rl --include=Cargo.toml "^name = \"$1\"" 🧰️framework ✏️s/🔌️plugins/🗄️stdio/📇️registry | head -1)"
  part="$1"; shift
  run "$part" --manifest-path "$manifest" "$@"
}
for part in ${*:-whole named outside}; do
  case "$part" in
    whole) run whole -p semio-plugin-interpreter-core-laws -p semio-plugin-runtime-instances ;;
    named) run named -p semio-os-mcp -p semio-os-mcp-routing -p semio-os-mcp-dispatch -p semio-os-mcp-tools-gateway -p semio-os-mcp-plugin-runtime \
      -p semio-os-store-sync-tests-2 -p semio-os-store-tests-01 -p semio-os-store-tests-03 -p semio-os-store-tests-08 -p semio-os-store-durable-group-tests \
      -p semio-plugin-reactor-turn -p semio-plugin-host-wake-driver -p semio-plugin-host-poll-events -p semio-plugin-guest-contract \
      -p semio-plugin-window-kits -p semio-plugin-tests-12-2 -p semio-plugin-retained-command-operation -p semio-renderer-wgpu-shell-tests-docs-1 \
      -- $filters ;;
    outside)
      outside semio-plugin-actor-input
      outside semio-s-artifact-stdio-contract-editing-artifact-tree-view
      outside semio-os-mcp-folder-pair
      outside semio-os-mcp-guest-document-codec ;;
  esac
done
for log in "$O"/laws-*.log; do echo "== $(basename "$log")"; grep -E "^test result|^test .* FAILED|panicked at|^error" "$log" | grep -v "ok\. 0 passed" | head -40; done
[ -z "$red" ] && echo LAWS-GREEN || echo "LAWS-RED$red"
