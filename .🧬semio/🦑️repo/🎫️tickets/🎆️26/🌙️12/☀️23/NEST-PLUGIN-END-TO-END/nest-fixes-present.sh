#!/bin/sh
# 🧷️ Fails when a fix that a worktree sync once took back is missing from the nest sources. Usage (repo root): sh <this file>
two="✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any"
three="✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
missing=0
has() { grep -qF "$2" "$1" || { echo "missing: $2 in $1"; missing=1; }; }
for tree in "$two" "$three"; do
  has "$tree/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest/🦀️.rs" "ToolRunState::Finalized"
  has "$tree/✏️editor/📌️panels/🗿️artifact/🦀️.rs" "SelectionMode::Multiple, SelectionMode::Single"
  has "$tree/✏️editor/🪛️artifact-editor/🦀️.rs" "with_original_edit_message"
  has "$tree/👁️viewer/🦀️.rs" "with_original_edit_message"
done
has "$two/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest/🦀️.rs" "windows::report::WINDOW"
has "$two/✏️editor/🧮️operations/🦀️.rs" "fn resting_angle"
has "$two/🖼️scene/🦀️.rs" "CANVAS_EXTENT: f64 = 520.0"
has "$three/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️layout/🦀️.rs" "gumballTarget"
has "$three/✏️editor/🚀️editor-assembly/🦀️.rs" "windows::report::WINDOW])"
has "✏️s/🔌️plugins/🪺️nest/⚙️engine/◻️planar/✅️verify/🦀️.rs" "fn between"
exit $missing
