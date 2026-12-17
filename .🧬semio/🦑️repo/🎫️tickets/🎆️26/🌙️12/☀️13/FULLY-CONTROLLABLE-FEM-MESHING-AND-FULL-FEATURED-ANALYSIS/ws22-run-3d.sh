#!/bin/sh
export WS22_LANE=m3b
D="$(dirname "$0")"
"$D/ws22-ct.sh" 3d m1 -p semio-s-artifact-fem-3d-model
"$D/ws22-ct.sh" 3d a2 -p semio-s-artifact-fem-3d-editor --test editor_app_2 set_mesh_settings
"$D/ws22-ct.sh" 3d a1 -p semio-s-artifact-fem-3d-editor --test editor_app mesh
"$D/ws22-ct.sh" 3d vj -p semio-s-artifact-fem-3d-editor-visual-job --lib -- --test-threads 3 --skip loads_supports
