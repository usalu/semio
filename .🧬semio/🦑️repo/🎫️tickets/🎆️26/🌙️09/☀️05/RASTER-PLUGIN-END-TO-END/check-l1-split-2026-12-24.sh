#!/usr/bin/env bash
# Checks the crates of crate-splits-on-l1.patch in /private/tmp/l1-split, first those that do not depend on window-actions.
# Start only when content or the coordinator hands over the build slot.
ticket=$(cd "$(dirname "$0")" && pwd)
check() {
  local name=$1; shift
  while true; do
    "$ticket/check-framework-crates.sh" check "$name" "/private/tmp/l1-split/🧰️framework/Cargo.toml" "$@"
    local rc=$?
    grep -q 'Capacity execution failed' "$ticket/🗑️generated/$name.txt" || return $rc
    sleep 600
  done
}
wgpu=semio-renderer-wgpu
check l1-split-check-first semio-framework-pixels semio-framework-pixels-tests semio-framework-surface-paint semio-framework-surface-paint-compositing semio-framework-surface-paint-document semio-framework-surface-paint-stroke semio-framework-surface-paint-tests $wgpu-engine-attach $wgpu-scene-state $wgpu-shell-document-policy $wgpu-shell-folder-restore $wgpu-shell-host-intake $wgpu-shell-settle semio-ui-retained-tree-canvas-content semio-ui-retained-tree-paint-content semio-ui-retained-tree-tree
first=$?
check l1-split-check-last $wgpu $wgpu-engine-attach-tests-2 $wgpu-host-winit $wgpu-shell-actions $wgpu-shell-frame-pumps $wgpu-shell-keys $wgpu-shell-pointer $wgpu-shell-tests-chrome-6 $wgpu-shell-tests-docs-1 $wgpu-shell-tests-docs-2 $wgpu-shell-tests-docs-3 $wgpu-shell-tests-input-1 $wgpu-shell-tests-input-3 $wgpu-shell-tests-windows-2 $wgpu-shell-window-actions
last=$?
exit $((first ? first : last))
