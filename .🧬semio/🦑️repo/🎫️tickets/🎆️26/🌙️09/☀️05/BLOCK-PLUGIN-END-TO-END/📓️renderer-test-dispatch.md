# Renderer test dispatch and graph-free route

The observed renderer run receipt 20261227T013043049Z-89129-p4hagu captured sources and entered a 2294 MB graph slice. The cancelled dry run also entered graph.host.plan. This is consistent with the live dispatch; it does not establish that the option was lost.

The build front door in 🏗️build/🚪️door/🟦️.ts routes ordinary run to the full implementation; test-file is a light operation. The invocation planner (🏗️build/🧭️invocation/🛰️plan/🟦️.ts, lines 41–53) parses and resolves the invocation and asks the resident planner for a task graph. The client profiles its service exchange as graph.host.plan (🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs, line 469).

buildInvocationGraphSelectionV1 (🏗️build/🕸️graph/🚪️admission/🟦️.ts, lines 378–386) reads --exclude-dependencies before the -- boundary and chooses {kind: tasks, tasks: [root], excludeDependencies: true}. This is still a graph slice, not a bypass. Its closure code avoids ordinary dependent tasks, while admitting source owners required by declared inputs, including transitive input groups (lines 331–343). The renderer target declares default, ^default and reads inputs. The slice can therefore include input owners even when dependency tasks are not scheduled. The cause of the particular 2294 MB allocation was not independently established. A dry run still plans tasks, so graph planning is expected; it does not imply execution.

The target implementation at 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/📜️script.ts sets SEMIO_TEST_LEVEL=long, runs two files with the renderer Vitest config and then runs the Bun gesture oracle. The documented repo test-file light route plans these exact files without reading the graph:

```sh
SEMIO_TEST_LEVEL=long repo test-file --language=en \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/🟦️.tsx' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️world3d-pick-bounds/🟦️.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔮️world3d-gesture-oracles/🟦️.ts'
```

repo test-file --dry-run --json --language=en on the first two files selected Vitest, DOM environment, the renderer package root and config ../../🧪️tests/🎚️config/🟦️.ts (receipt 20261227T013901296Z-7977-g7w3fz). The dry run on the third selected Bun (receipt 20261227T013942815Z-9360-u62fen). The light runner dispatches files individually and uses its own admission, timeout and reporting, so this is a focused equivalent of the authored test files rather than a target-level build/cache receipt. These were dry runs only; no tests or graph builds were started.
