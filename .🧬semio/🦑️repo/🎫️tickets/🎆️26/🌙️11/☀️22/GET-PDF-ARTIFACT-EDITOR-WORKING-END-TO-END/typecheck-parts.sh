#!/bin/sh
# 🔎️ Typechecks every TypeScript folder the suite repairs touched, one part at a time.
export LC_ALL=en_US.UTF-8
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; cd "$T/../../../../../../.." || exit 1
M=🧰️framework/🔨️modules; O=🧰️framework/🛍️products/💻️os/🔨️modules; E="$O/📺️renderer/🧑‍🎨engine"; S="$E/🧱️elements/🏛️ShellHost"; H=🌎️hub/🧪️tests
code=0; n=0
part() { n=$((n + 1)); echo "=== part $n: $*"; repo typecheck --local --no-importers -- "$@" || code=1; }
part "$E/🧱️elements/📐️Canvas2dHost"
part "$E/🧱️elements/🗣️Interpreter/🧱️node-tree" "$S/📋️panel-hosting" "$S/🖱️shell-actions/🧭️input-funnel" "$S/🎯️input-ledger" "$S/🧵️backbone-worker/🖼️canvas-original"
part "$M/🖼️canvas/🎨️react-renderer" "$M/🖱️ui/🧱️elements/🌳️Tree/🍃️item" "$M/🎭️actor/📮️shard-client"
part "$E/🧪️tests/⏳️document-load-gate" "$E/🧪️tests/🧭️command-funnel"
part "$M/🌐️browser-bundle/🎯️action-handoff" "$O/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness" "$O/🔌️plugin/📇️registry/🧪️tests/✅️catalog-publication"
part 🌎️hub/🧪️testing/📖️source-readers "$H/🗺️open-plan-checks" "$H/🎁️trusted-stdio-gis-bundle-check" "$H/🌍️gis-map-fixtures" "$H/🏛️trusted-catalog-fixtures"
part "$S/⚡️host-effects" "$S/🛫️spawned-session" "$S/🧩️shell-core-state"
exit "$code"
