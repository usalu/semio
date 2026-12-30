# UI React package source preflight

Run 20261228T032321665Z-33556-jble44 used the current generated-owner-aware source walker on the physical @semio-tech/ui-react package root entry (🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx). It returned BUILD_SOURCE_UNPARSEABLE for importer 🎯️targets/⚛️react/📑️panel-chrome-tab-bar/🟦️.tsx, with the absent 🧱️elements/🖼️Panel/⌨️keyboard-open/🟦️.ts. This is a genuine package-entry failure, not a Vite build or browser validation.

The reproducible owner-level route is repo tools exec --light bun -- -e with these operations: import build/🕸️graph/📥️inference/🟨️.mjs and await libraryBootstrap; import build/👁️observation/🟨️.mjs, inference/🧭️script-inputs/🟨️.mjs, inference/📦️project-nodes/🟨️.mjs and inference/🔎️owner-discovery/🟨️.mjs; obtain projectGeneratorContractsV1(workspace) inside observeInferenceSnapshotV1; make createScriptInputCache({workspaceRoot:workspace}); bind cache.generatedOutput to readBuildProducedCompileOutputV1(path,workspace,contracts,undefined,context); call relativeScriptInputs([absolute package root entry],workspace,cache,true) inside observeInferenceSnapshotV1. The source walk is bounded to that package entry and its closure. No graph daemon, Cargo, Vite or packaging writer was used.

The general walker resolves workspace packages using TypeScript module resolution and follows actual source edges, while generated producer results can substitute a promised output and declared source entries. The earlier Flow-root walk passed while this direct package walk fails; the precise edge or generated boundary by which the former omitted the UI entry has not been demonstrated, so no resolver defect is asserted. Starting from the actual physical package entry supplies the missing coverage explicitly.

## Rerun after keyboard-open implementation

The same package-entry generated-owner-aware resolver passed with 329 rows and exit 0 in run 20261228T032640525Z-43565-k211lm. It reported no further missing source edge. This verifies source resolution for the package entry only, not named exports, Vite compilation or runtime behavior. No Cargo, Vite or packaging action was performed.

## OS dev and React renderer package entries

The same generated-owner-aware bounded resolver was run sequentially on the actual package root entries. @semio-tech/framework-os-dev passed with 326 rows. @semio-tech/framework-renderer-react failed on the first missing source: 🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx imports absent 🧱️elements/🛠️ShellHelpers/➕️ellipsis-label/🟦️.ts. The typed failure was BUILD_SOURCE_UNPARSEABLE. Run 20261228T032758141Z-47686-22go41 exited 1. No further missing edge was sought, and no Cargo, Vite or packaging action was performed.

## Renderer rerun after ellipsis owner

The same React renderer package-entry generated-owner-aware source walk passed with 2,181 rows and exit 0 in run 20261228T033156716Z-59544-odybk8. It found no further missing source edge. It does not validate named exports, Vite compilation or runtime behavior. No Cargo, Vite or packaging action was performed.
