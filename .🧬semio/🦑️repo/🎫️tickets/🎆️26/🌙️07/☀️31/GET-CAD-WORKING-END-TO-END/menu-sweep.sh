#!/bin/sh
# 🧹️ Verifies the explicit menu-command rewrite: the window-kits (context-menu) tests, then `cargo check --tests` of every touched plugin editor crate, one admitted run; results in 🗑️generated/menu-sweep.log.
# Usage: sh menu-sweep.sh   @see admit.sh
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
P=/Users/ueli/Documents/semio/✏️s/🔌️plugins
L="$T/🗑️generated/menu-sweep.log"; : > "$L"
S="🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
failures=0
run() {
  name=$1; dir=$2; shift 2
  ( cd "$dir" && sh "$T/rust-native.sh" "$@" ) >> "$L" 2>&1
  status=$?
  echo "RESULT $name exit $status" >> "$L"
  if [ "$status" -ne 0 ]; then failures=$((failures + 1)); fi
}
W="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📦️packages/🦀️rust"
run window-kits "$W" test -p semio-plugin-window-kits --lib
run window-kits-omission "$W" --config 'profile.test.package.semio-plugin-window-kits.debug-assertions = false' test -p semio-plugin-window-kits --lib unknown_rows_do_not_modify_the_previous_row
run cad "$P/📐️cad/🗿️artifacts/📐️cad/$S" check --tests -p semio-s-artifact-cad-cad-editor
run dag "$P/🕸️dag/🗿️artifacts/🕸️dag/$S" check --tests -p semio-s-artifact-dag-dag-dag
run flow "$P/🌊️flow/🗿️artifacts/🌊️flow/$S" check --tests -p semio-s-artifact-flow-flow-editor
run procedural2d "$P/🌀️procedural/🗿️artifacts/🌀️generation2d/$S" check --tests -p semio-s-artifact-procedural-2d-editor
run procedural3d "$P/🌀️procedural/🗿️artifacts/🧊️generation3d/$S" check --tests -p semio-s-artifact-procedural-3d-editor
run process "$P/🏭️process/🗿️artifacts/🧊️process3d/$S" check --tests -p semio-s-artifact-process-process3d-editor
run puzzle "$P/🧩️puzzle/🗿️artifacts/🖐️5d/$S" check --tests -p semio-s-artifact-puzzle-5d-puzzle5d
run jack "$P/🔱️trinity/🗿️artifacts/🔌️jack/$S" check --tests -p semio-s-artifact-trinity-jack-jack
run rewriting "$P/🔱️trinity/🗿️artifacts/♻️rewriting/$S" check --tests -p semio-s-artifact-trinity-rewriting-editor
run writer "$P/✒️writer/🗿️artifacts/✒️writer/🏅️standards/🔖️1/📦️packages/🦀️rust" check --tests -p semio-s-artifact-writer-writer-v1
run sequence "$P/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/📦️packages/🦀️rust" check --tests -p semio-s-artifact-sequence-sequence-v1
echo "menu-sweep done" >> "$L"
test "$failures" -eq 0
