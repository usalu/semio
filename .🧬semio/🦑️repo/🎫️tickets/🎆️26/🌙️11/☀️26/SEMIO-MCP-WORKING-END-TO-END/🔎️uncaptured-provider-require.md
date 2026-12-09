# Uncaptured Provider Require at the Cargo Manifest Gate

## Symptom

`repo run semio-hub-<plugin>-component:component:prototype` failed before compiling:
`Uncaptured implementation require refused: .../🛠️repository-tooling/🔌️provider/🟦️.ts (required by 🔌️providers/🟦️.ts)`
with diagnostic `declared:false, targetImage:false`.

## Root cause

- `loadScriptProviderSyncV1` (`🧰️framework/🔨️modules/🏃️process/🔌️providers/🟦️.ts`) requires a provider module by a computed absolute path.
- The bun closure loader admits such a require only if the module is an image of the sealed closure (`declaredTarget`: `semio-root:` edge or `images.has`).
- The `ComputedImportSites` row of `🔌️providers/🟦️.ts` had `"roots": []`, so no provider module was ever declared. They had been in the door closure only by accident of other static edges; the peer's closure trim (door closure reduced, `DoorHeadroom`, removal of `🚪️command/🌱️live`) removed that accident.
- Not a loader strictness regression: `targetImage:false` shows the file was simply absent from the sealed snapshot.

## Fix

- `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json`: the providers row now lists the 9 designated provider modules as `roots` (the coordinator's edit is correct and necessary; kept).
- The edit has no effect until the sealed door snapshot is promoted: ran `SEMIO_REPO_SEAL=promote repo` (exit 0, snapshot cc8aaf49e28a). Any machine must promote once after receiving this change.
- `SEMIO_REPO_SEAL=live` is no longer accepted (only `sealed|promote`).

## Test

- Added language-agnostic fixture cases `declared-root-require` (ok) and `undeclared-root-require` (refused, code `require`) to `📥️source/🔏️closure/🧪️tests/🧭️sites/🔣️.json`.
- Existing `🧪️tests/🧭️closure-law` test "declared roots ... hold" asserts every declared root exists, is captured and is an edge of its owner.
- Run with pinned bun: the sites test passes all 5 tests with the fixture minus the two peer cases below (copy in the scratchpad); the real file stops at the peer's `installed-dynamic` case before reaching mine in order.

## Verification

- `repo run semio-hub-note-component:component:prototype` now logs `Cargo manifests are valid.`, `All imports of the command implementation resolve (3697 files).`, starts the graph service and reaches `graph.host.plan` (log `🗑️generated/run3.log`; stopped by my 560 s timeout while planning, before compiling).

## Open, not caused by this change (peer work in progress)

- Vite/installed dynamic import: the sites fixture case `installed-dynamic` (peer, 14:39) fails: `import("fake-pkg")` is refused with importer `""`. The `pendingInstalled` counter in the `onResolve` hook of `🍞️bun/🟦️.ts` is exhausted by the extra importer-less physical re-resolutions bun issues for a rewritten `semio-installed:` target. Different mechanism than the provider require; `installed-absolute-without-resolution` (expects refusal) also conflicts with the `owned` early return. Left to the peer who is editing that loader and test (last edit 14:42).
- `🧪️tests/🧭️closure-law`: 3 failures unrelated to this change (new row `🏗️build/🚉️land/🧊️image/🟦️.ts` not entering any closure; unresolved test-file sites in `📡️replication`, `💻️os`, `🕸️graph/🕰️generations/🧩️assembly`; `ajv` concrete-path refusal).
- `repo test-file <path>` currently exits 130 / "File is outside the checkout" for these paths; the pinned bun path was used instead.
