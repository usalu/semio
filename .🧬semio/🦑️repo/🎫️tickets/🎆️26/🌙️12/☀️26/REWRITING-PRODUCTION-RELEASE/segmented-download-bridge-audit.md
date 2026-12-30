# Segmented download bridge audit

The live renderer named-import audit `20261230T043418221Z-66723-l9wxeo` scanned 1,218 files and 8,583 import pairs. It reported exactly two missing-file bindings, both to the same absent provider, and no candidate missing names:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts:14` imports `framePluginBridge` from `./📤️segmented-download/bridge.ts`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts:5` imports the same binding from `../📤️segmented-download/bridge.ts`.

The audit is scoped to its authored renderer scan and reports candidates, not a complete TypeScript or runtime proof. The ticket's source preflight deliberately seeds all production renderer engine files, so it reaches these WGPU importers even without proving they are in the selected React browser bundle. The prior exact Rewriting `linkDistributionEntry` observation used renderer `react`, reached 2,282 modules and reported no problems on December 27 (`react-entry-live-link.md`); it predates this live source state and does not establish current closure membership. The entrypoint dynamically resolves `virtual:semio-active-renderer`. These facts do not prove that the current exact React release closure reaches this WGPU bridge, or that it does not. No new closure planner or build was run. Provider recovery remains with its existing owner.
