#!/bin/sh
# 🧭️ Files of the initial renderer graph that import a 3D or node-graph package or entry directly. Run from the workspace root.
repo tools exec --light bun -- "$(dirname "$0")/static-graph.ts" '^(three($|/|-)|@react-three/|troika|@monogrid|@xyflow/react$|@semio-tech/ui-react/(scene|flow)$|@semio-tech/framework/infinite/world/r3f|@semio-tech/infinite-world-r3f)' "$PWD/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx" 2>&1 | grep -v '^Run'
