#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")" && while [ ! -f rustfmt.toml ]; do cd ..; done
base='✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any'
files=("🚪️io/🦀️.rs" "🚪️io/🧪️tests/🔬️unit/🦀️.rs" "🚪️io/🗺️geometry-import/🦀️.rs" "✏️editor/🧭️app-manifest/🦀️.rs" "✏️editor/🎮️commands/📥️io/🦀️.rs" "✏️editor/📣️fault-notices/🦀️.rs" "✏️editor/🦀️.rs" "🧬️schema/🧪️tests/🔭️integration/🎞️spatial-media.rs" "✏️editor/🪟️editor-and-interaction-scope/🦀️.rs")
until SEMIO_LANGUAGE=en repo tools exec --light rustfmt -- --version | grep '^rustfmt'; do sleep 30; done
SEMIO_LANGUAGE=en repo tools exec --light rustfmt -- --edition 2021 --check "${files[@]/#/$base/}"
echo "rustfmt exit $?"
