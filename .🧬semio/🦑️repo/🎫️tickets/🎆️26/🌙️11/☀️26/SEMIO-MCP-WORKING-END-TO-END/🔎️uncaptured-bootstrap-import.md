# Uncaptured bootstrap import of the catalog publication provider

## Symptom
`repo run semio-hub-stdio-text-component:component:prototype` failed with "Uncaptured implementation import refused: /Users/ueli/.l/3f08/s/repo-5/✏️s/.../📣️publication/🟦️.ts (imported by .../🔁️bootstrap/🟨️.mjs)".

## Root cause
Not the ComputedImportSites row, memo, count or roots base. The sealed image snapshot (`implementation/<id>/db06586a....json`) has root `/Users/ueli/Documents/semio`, carries the file and the `semio-root:✏️s/...publication/🟦️.ts` import entry of the bootstrap. A fresh capture against both workspace and `repo-5` also admits it.

The graph now reads project source from a snapshot (`sourceRoot` repo-5) while the implementation image stays rooted at the workspace. `catalogBuildContributionsV1` in `🔎️owner-discovery/🟨️.mjs` built the provider module path with `join(workspaceRoot, path)`, where `workspaceRoot` is the project (snapshot) root, and passed it to `importRevision`, which in captured mode does `import(fileURLToPath(url))`. That path lies outside the image root, so the captured loader's `declaredTarget` finds no `semio-root:` entry and refuses. Only owners that need catalog contributions reach it, hence "path specific".

## Fix
`catalogProviderModuleV1(path, workspaceRoot, captured)` resolves the provider module under the captured image root (`import.meta.semioCapturedPhysicalSources.root`) and under the project source otherwise. The provider is implementation code, so the image is its authority. The check is unchanged.

## Files
- 🔎️owner-discovery/🟨️.mjs, 🟨️.d.mts
- 🔎️owner-discovery/🧪️tests/🪗️provider-module/{🟦️.ts,🔣️.json,🧬️schema/🔣️.json}
