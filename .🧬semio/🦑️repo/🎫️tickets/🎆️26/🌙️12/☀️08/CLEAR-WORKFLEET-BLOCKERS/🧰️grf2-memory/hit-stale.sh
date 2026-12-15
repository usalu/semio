#!/bin/zsh
cd /Users/ueli/Documents/semio
D="$(cd "$(dirname "$0")" && pwd)"
export SEMIO_TEST_ARTIFACT_DIR=/private/tmp/grf2art PROBE_OWNER="@semio-tech/framework-plugin-interpreter" PROBE_TARGETS='["build","test"]'
SHARED="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs"
OWN="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/📦️packages/🦀️rust/📜️script.ts"
cp "$SHARED" /private/tmp/grf2art/shared.bak; cp "$OWN" /private/tmp/grf2art/own.bak
restore(){ cp /private/tmp/grf2art/shared.bak "$SHARED"; cp /private/tmp/grf2art/own.bak "$OWN"; }
trap restore EXIT
rm -rf /private/tmp/grf2art/persist-probe-derive /private/tmp/grf2art/persist-probe-adopt /private/tmp/grf2art/fleet-store; mkdir -p /private/tmp/grf2art/fleet-store
echo "== derive"; bun "$D/probe-fleet.mjs" 0 40 derive 2>&1 | tail -1 | cut -c1-300
echo "== adopt, nothing edited"; bun "$D/probe-fleet.mjs" 0 40 adopt 2>&1 | tail -1 | cut -c1-300
printf '\n// grf2 unrelated edit\n' >> "$SHARED"
echo "== adopt after a comment-only edit of a file inside the shared script closure"; bun "$D/probe-fleet.mjs" 0 40 adopt 2>&1 | tail -1 | cut -c1-300
cp /private/tmp/grf2art/shared.bak "$SHARED"
printf '\n' >> "$OWN"
echo "== adopt after a real edit of the owner's own script"; bun "$D/probe-fleet.mjs" 0 40 adopt 2>&1 | tail -1 | cut -c1-300
