#!/bin/sh
# Rebuilds STAGE-UI from the live tree merged with STAGE-SIGNING and STAGE-OPTIMISE, then applies the UI changes.
set -e
cd "$(dirname "$0")"
rm -rf STAGE-UI
P="✏️editor/🖼️page"
python3 -I stage-ui.py "$P/🪟️windows/🦀️.rs" "$P/🔎️inspector/🦀️.rs" "$P/🎬️actions/🦀️.rs" "$P/🧭️view-controls/🦀️.rs" "$P/🧭️view-controls/🧰️tool-rows/🦀️.rs" "$P/✍️authoring/🦀️.rs" "$P/🧱️model/🦀️.rs" "$P/🖌️graphics/🦀️.rs" "$P/🧭️geometry/🦀️.rs" "$P/🗺️scene/🦀️.rs" "$P/🗺️scene/🔡️type3-text/🦀️.rs" "$P/🖼️page-picture/🦀️.rs" "$P/📤️export/🦀️.rs" "$P/🧪️tests/🔬️unit/🦀️.rs" "$P/🧪️tests/🔬️unit/🌈️paint-fidelity/🦀️.rs" "$P/🧪️tests/🔬️unit/🧪️paint-fidelity.json" "🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🦀️.rs" "$P/🖐️manipulation/🦀️.rs" "$P/🧱️model/📦️packages/🦀️rust/🦀️.rs" "$P/♿️text-layer/🦀️.rs" "✏️editor/🫧️transient/🧵️work/🦀️.rs" "$P/📝️form-widgets/🦀️.rs" "$P/🧪️tests/🔬️unit/📝️form-widgets/🦀️.rs" "$P/🧪️tests/🔬️unit/🧪️form-widgets.json"
python3 -I stage-ui.py "✏️editor/🖼️page/🔭️view/🖼️thumbnails/🦀️.rs" "✏️editor/🖼️page/🔭️view/🎬️actions/🦀️.rs" "✏️editor/🖼️page/🔭️view/🦀️.rs" "✏️editor/🦀️.rs" "✏️editor/🧰️kit/🧾️pdf17/🦀️.rs" "✏️editor/🖼️page/🧪️tests/🔬️unit/🧪️view-controls.json" "✏️editor/🖼️page/🧪️tests/🔬️unit/🧪️palette.json" "✏️editor/🖼️page/🧪️tests/🔬️unit/🧭️palette/🦀️.rs" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️window-scope/🔣️.json" "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️window-scope/🟦️.ts"
python3 -I stage-ui-transparency.py
./🗑️generated/oracle-venv/bin/python -I stage-ui-transparency-fixture.py >/dev/null
python3 -I stage-ui-forms.py
./🗑️generated/oracle-venv/bin/python -I stage-ui-forms-fixture.py
for extra in stage-ui-tools.py stage-ui-keys.py stage-ui-polish.py; do [ ! -f "$extra" ] || python3 -I "$extra"; done
