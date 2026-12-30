#!/bin/sh
# 🩹️ Stack B, applied only once stack A compiles and its native tests are green. Usage: sh <this file> [--check] (--check dry-runs A and B together while A is not applied)
# >>> PATCH LIST B: in apply order; a trailing "?" means only if the file exists.
PATCHES_B="
2d:99-remove-readtext
3d:185-boolean-machine?
3d:185b-review-machine?
3d:186-stepped-sweeps?
3d:187-stepped-utilities?
3d:188-stepped-queries?
3d:188b-review-slices?
3d:189-atomic-publication?
3d:189b-publication-gaps?
2d:18-dxf-import
2d:b4-length-unit
2d:c4a-binary-lane
2d:b3-scene-cache-receipt
2d:b5-vector-faults
2d:b5g-vector-faults-gis?
2d:b6-file-transfer
3d:302-lengths
3d:301-3d-import
3d:300-3d-export
3d:303-io-journeys
3d:190b-stepped-modelling?
3d:191-stepped-union?
3d:192-stepped-sections?
3d:193-stepped-measures?
3d:304-generation-capacity
3d:305-command-arguments
3d:306-graph-authoring-and-clipboard
2d:b7-graph-authoring
3d:307-document-picker
3d:308-shared-file-io
3d:194-stepped-placements?
3d:195-stepped-hull?
3d:196-stepped-reach?
3d:197-stepped-fits?
3d:308b-editor-instance-split
3d:309-stepped-file-io
3d:310-cluster-paste
3d:414-show-mode-descriptions
3d:415-one-format-list
"
# <<< PATCH LIST B
export PATCHES_B
exec sh "$(dirname "$0")/apply-all.sh" "$@"
