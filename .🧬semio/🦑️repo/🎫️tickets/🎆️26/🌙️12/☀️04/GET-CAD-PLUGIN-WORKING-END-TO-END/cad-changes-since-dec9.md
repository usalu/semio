# 📐 CAD changes since 2026-12-09 02:36 UTC

Read-only audit. Last known-good: CAD plugin browser acceptance 52/52 at 2026-12-09 02:36 UTC (03:36 CET).

## Method and summary

- Git history: `git log --since="2026-12-09 02:36 UTC"` over the scope returns one commit, `2dab52f8517` (2026-12-09 22:49 +0100 = 21:49 UTC), which is the prime suspect. It touches 41 files in scope.
- Working tree (uncommitted, Dec 10): 7 files differ from HEAD (`git diff --stat HEAD`), all in the hub cad-authenticated-root test. Plus 2 `Cargo.lock` files.
- File mtimes after the cutoff: 35 files across the scope. Timestamps run 2026-12-09 11:16 UTC onward, and 2026-12-10.
- Not in scope for change: `🌎️hub/🧪️tests/🔐️cad-root-ingress` and `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad` had no changes.
- Checked: all relative imports in the 20 changed TS/JS files resolve on disk (0 missing). The 3 new Cargo lock crates exist (`semio-os-store-durable-group-commit`, `semio-framework-io-base64`, `semio-framework-kernel-identity`). The `@semio-tech/framework/time-travel/testing/*` exports all resolve (0 missing). The `verify time-travel` route is wired.
- Not checked: bare workspace specifiers against an installed `node_modules`, TypeScript type-checking, and any build or test run (read-only audit).

## Top risks

1. **HIGH: spatial kernel runtime import has no built output.** `🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts` (commit 770) replaced a file-based load of `📦️packages/🦀️rust/🕸️bindings/semio_session.js` + wasm with `import("@semio-tech/s-spatial-kernel-semio-session")`. The package root has no `semio_session.js`, `semio_session.d.ts` or `semio_session_bg.wasm`. They exist only under the gitignored `🕸️bindings/`. No `node_modules/@semio-tech/s-spatial-kernel-semio-session` link is present in the rust package. The new `📋️project.json` `compileOutputs` expects root-level outputs, and `📜️script.ts` only lists them in `PreviewGeneratedScript`. Until the wasm target is re-run and the package is linked, the spatial import fails.
2. **HIGH: dev spatial test route rewired.** `✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript/📜️script.ts` (commit 770) replaces the `runVitest` call with `withRepositoryWasmPackageV1` plus a `wasm.json` `sourceOwner` check. This makes the CAD spatial test depend on `.🧾️store/wasm.json` and the package name match.
3. **MEDIUM-HIGH: two-client CAD root test replaced by an adapter.** `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts` (commit 770) lost 189 lines of genuine two-client logic and is now a 13-line vitest adapter over `🏃️scenario.ts`. The sibling modules (`🧬️reload`, `🧬️session`, `🧬️creation`, `🧬️exchange`, `🧬️convergence`) still exist, so coverage may be intact, but the 52/52 run used the old file.
4. **MEDIUM: uncommitted scenario rewire.** `🏃️scenario.ts` (+202 in commit 770, plus uncommitted edits) now wraps the client in `withHubCadClientControlV1` and routes to `withHubCadRetainedSnapshotV1` when `SEMIO_HUB_CAD_RETAINED_DIGEST` is set. The default path passes through `body(control)` when no budget applies. Nesting closes with `})),` and has not been type-checked.
5. **MEDIUM: spatial vitest alias is conditional.** `🧪️tests/🎚️config/🟦️.ts` adds the spatial session alias only when `SEMIO_CAD_SPATIAL_SESSION` is set. Without it, any dev test importing the session package will fail to resolve.
6. **MEDIUM: spatial test coverage narrowed.** `🧪️tests/📋️bindings/🟦️.ts` lost its assertions on the generated `BrowserSession`. The module was deleted as a test subject, not replaced.

## File-by-file

| File | Change (commit 770 unless noted) | Risk |
|---|---|---|
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/📦️packages/🦀️rust/📋️project.json` | Adds `test-browser-acceptance` target running `verify time-travel --activated --scenario ...`. Wiring verified. | Low |
| `✏️s/🔌️plugins/📐️cad/🧪️tests/⏪️time-travel/` (4 new files: `🟦️.ts`, `🧪️contract/🟦️.ts`, `🧫️witness`, `🧬️schema`) | New time-travel acceptance scenario. Imports and package exports resolve. | Low |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock`, `Cargo.toml` | Adds 3 deps to the lock. Cargo.toml only reorders 2 members. Lock is also dirty in the working tree (+2). | Low |
| `✏️s/🔌️plugins/📐️cad/🧩️extensions/{aec-building,aec-building-structure,aec-building-energy,spatial-shape}/Cargo.lock`, `🏭️bridge/Cargo.lock` | Lock churn (+69/-2 each, +31/-2). | Low |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/...` (editor, examples, demo-session, catalog) | Small edits (1 to 9 lines each). Stat read only, not diff-read. | Low |
| `✏️s/🧑‍💻dev/📐️cad/Cargo.lock` | Adds `semio-framework-io-base64`, `semio-framework-kernel-identity` and `semio-os-store-durable-group-commit` (+34/-2). Lock is dirty in the working tree (+38). | Low |
| `✏️s/🧑‍💻dev/📐️cad/📦️packages/🟦️typescript/📜️script.ts` | Spatial test now uses `withRepositoryWasmPackageV1` and `wasm.json`. | High |
| `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts` | Adds conditional spatial session alias via `SEMIO_CAD_SPATIAL_SESSION`. | Medium |
| `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/🟦️.ts` | Passes `openOwnedSpatialSessionV1` into test dependencies. | Medium |
| `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/📦️publication/` (new `🟦️.ts`, `🧬️schema.json`) | `readSpatialSessionHandoffV1`, `openOwnedSpatialSessionV1`. Not read in full. | Medium |
| `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/🎒️test-dependencies/🟦️.ts`, `🧪️tests/semio-tech-cad-js-spatial-kernel-semio/🟦️.ts` | Uses `new SemioGeometrySession(openSession)`. Matches the constructor's factory parameter. Imports `@semio-tech/s-spatial-kernel-semio-session-ts`, which is defined in the session TS package.json. | Low-Medium |
| `🌎️hub/🧩️compositions/📐️cad/🧩️component/🔣️.json` | Regenerated: +4812/-4746. Top-level keys and `manifest` length unchanged; order churn only. | Low |
| `🌎️hub/🧩️compositions/📐️cad/🧩️component/🛂️.descriptor.semio` | Binary, 77301 to 78165 bytes. Content not inspectable as text. | Low-Medium |
| `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🟦️.ts` | 189 lines removed, replaced with a 13-line vitest adapter. | Medium-High |
| `.../📐️cad-authenticated-root/🏃️scenario.ts` | +202 (commit 770). Uncommitted: wraps client in `withHubCadClientControlV1`, adds retained-digest route. | Medium |
| `.../📸️retained/🟦️.ts`, `.../📸️retained/🧬️schema/🔣️.json` (new, staged A) | Retained snapshot selection. Active only when the digest env var is set. Imports resolve. | Low-Medium |
| `.../🧪️tests/retained-selection.{json,test.ts}` (new, staged A) | Test uses Ajv (root dev dep 8.20.0) and `bun:sqlite`. Test only. | Low |
| `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts` | Bindings load replaced by bare package import. | High |
| `.../📦️packages/🦀️rust/📋️project.json` | `compileOutputs` expects root-level `semio_session.js/.d.ts`, which do not exist. | High (with above) |
| `.../📦️packages/🦀️rust/package.json` (new) | Package name `@semio-tech/s-spatial-kernel-semio-session`, differs from project name `...-semio-session-rs`. Import uses the former. | Medium |
| `.../📦️packages/🦀️rust/📜️script.ts` | Preview and check paths only. Does not generate root outputs. | Medium |
| `.../🧪️tests/📋️bindings/🟦️.ts` | Assertions on generated `BrowserSession` removed. | Medium |
| `.../🧪️tests/🌐️browser/🟦️.ts`, `.../🧪️tests/📦️publication/` (new), `.../🧬️schema/📦️wasm.json` (new) | Browser test adjustments, publication test, schema. Consistent with sourceOwner and package name. | Low-Medium |
| `.../📦️packages/🦀️rust/.🧾️store/wasm.json` | Gitignored generated output (Dec 9 15:29). | Low |

## Half-finished or unresolved items

- Spatial kernel package import has no built root outputs and no verified workspace link (see risk 1).
- The `-rs` and non-`-rs` package names both exist for the spatial session. Confirm the import name matches the workspace package that gets linked.
- The `test-browser-acceptance` target is new, so the 52/52 run was likely via a different path. Confirm which command produced 52/52.
- No type-check, build or test run was done in this audit.
