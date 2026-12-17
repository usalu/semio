#!/bin/sh
export WS22_LANE=m3b
D="$(dirname "$0")"
"$D/ws22-ct.sh" 3d m2 -p semio-s-artifact-fem-3d-model
"$D/ws22-ct.sh" 3d p1 -p semio-s-artifact-fem-3d-editor-panels
"$D/ws22-ct.sh" 3d e2 -p semio-s-artifact-fem-3d-engine
