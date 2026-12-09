# React Mounted Scene Paging Actions

React's normal window refresh advertises the generic scene-resource marker on the addressed body. Action and command-bar view construction instead used `withMountedScenePagingV1`, which selected mounted World3d kinds only. React's scene bridge registers Canvas2d lanes and the common segment reader verifies ownership and reconstructs the complete lane. Thus a mounted Canvas2d Section could lose the receiver marker in an action view and render inline.

The action helper now selects both mounted `canvas-2d` and `world-3d` bodies; other families and unmounted kinds remain excluded. Existing request preservation, stale-marker replacement and context capacity behavior are unchanged. The six-case language-neutral JSON fixture and Python SQLite oracle test empty, Canvas, World, both, unsupported, duplicate instances and preserved page requests. The focused real-module Bun test failed before the change (run 20261209T041357933Z-65423-vlylnk) and passed afterward (run 20261209T041422173Z-66398-my5vav, 19 assertions).

The existing React Vitest suite was not executed: direct light Vitest lacked the required issued policy, and the supported test-file invocation started a large fresh source capture; that owned invocation was stopped, exit 130, before any test verdict. No live React or browser test was performed. WGPU advertising was not changed.

Changed: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️scene-paging/🟦️.ts` and its `🧪️tests/🔣️.json`, `🐍️.py`, `🟦️.test.ts`.
