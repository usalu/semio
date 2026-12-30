#!/bin/sh
# 🏎️ Stack C (speed), applied only once stack B compiles and its native tests are green. Usage: sh <this file> [--check] (--check dry-runs the stacks not yet applied together)
eval "$(sed -n '/^PATCHES_B="/,/^"/p' "$(dirname "$0")/apply-b.sh")"
# >>> PATCH LIST C: in apply order; a trailing "?" means only if the file exists.
PATCHES_C="
2d:c0-speed-baseline?
flow:05-list-input-rule
flow:06-clock-stride-declared-work
flow:07-extension-reply-size
flow:08-evaluate-second-caller-waits
2d:c-1-refresh-scope?
2d:c-3-scene-pages?
2d:c-4-path-reuse?
2d:b2-direct-wire-journey
2d:c-2-keep-by-revision?
2d:c-5-no-full-clone?
3d:401-preview-early?
3d:402-resume-without-resend?
3d:404-binary-mesh?
3d:404a-binary-mesh?
3d:404b-binary-mesh?
3d:405-level-command?
3d:406-ui-touch?
3d:407-chain-no-stall?
3d:408-one-refresh?
2d:c-6-shown-record?
3d:409-settle-cause?
3d:410-replay-refusals?
3d:411-gone-targets?
3d:412-command-replay-parity?
2d:c-7-retained-delete-wires?
2d:c-8-retained-wire-refusals?
2d:c-9-retained-indexed-generation?
2d:c-10-retained-number-type?
2d:c-11-retained-table-refusals?
2d:c-12-authoring-slider-range?
2d:c-13-authoring-param-refusals?
2d:c-14-authoring-variable-ports?
2d:c-15-retained-flow-presence?
flow:09-cycle-fails-only-its-nodes
flow:10-node-bypass-and-disable
"
# <<< PATCH LIST C
export PATCHES_B PATCHES_C
exec sh "$(dirname "$0")/apply-all.sh" "$@"
