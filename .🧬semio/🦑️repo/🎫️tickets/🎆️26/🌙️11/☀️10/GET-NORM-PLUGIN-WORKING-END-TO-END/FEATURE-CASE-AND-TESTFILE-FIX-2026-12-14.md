# 🧪️ Feature-Case Routing and test-file Config Refusal, 2026-12-14

## Verdicts

| Item | Verdict |
|---|---|
| 1. insert-bindings, sparse-patch "not exercised" | Fixed. |
| 1. mutation-aggregate "not exercised" | Routing fixed. One real failure remains in EN1997, owned by someone else's unfinished work (see below). |
| 2. demo-referential-integrity | Fixed. |
| 3. `test-file.vitest.config-invalid` | Fixed at the root. |

## 1. Why the cases were "not exercised"

`repo test-file` routes a `🟦️.ts` beside a `🥒️.feature` to the case runner (`repo-case`) with `cases <owner> <level> --case <slug>`. The level is `--level`, else `SEMIO_TEST_LEVEL`, else `quick`. The case runner (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/⚖️parity/📋️orchestration/🟦️.ts`) selects the scenarios tagged at or below the level. A single-case run counts a case with zero executed scenarios as `not-exercised`, and `testRunExitCode` turns that into exit 1. The printed reason ("recorded no-oracle decision ... discharged by the subject phase") is a generic message that does not name the real cause.

Cause: all scenarios of the three features were tagged `@level-long`, so the default quick run executed nothing. This was a tagging problem, not a step-binding or path problem or a runner bug. Siblings that pass (`edit-bindings`, `payload-bindings`, `nested-edit`) carry `@level-quick`.

Fix: every scenario of the three features measured at a few seconds each (module load dominates), so all are now `@level-quick`.

Running them for real exposed three genuine failures that the quick-level skip had hidden:
- `📥️insert-bindings`: the committed census listed 236 insert rules, but the Rust edit rules now declare 239 (EN1993 `cases`, EN1998 `tankShellAssessments` and `tankShellAssessments[].sections`).
  - Added the 3 rows to `🧫️fixtures/📥️insert-bindings/🧫️cases/🔣️.json`.
  - Set min/max items to 239 in the fixture schema.
  - Set the census to 239 in the feature text and in `🟦️.ts`.
  - The default-row seeder of `🟦️.ts` could not derive rows for `allOf` item schemas or `minLength` strings, so it now handles both. Without this, the new EN1998 rules failed.
- `🩹️sparse-patch`: passes.
- `🧬️mutation-aggregate`: EN1997 mutation aggregate `🧬️schema/🧬️mutations/🔣️.json` does not list the leaf `🏛️change-load-case-precautions`, although the leaf directory exists and `🚪️io/📝️text/🧬️mutations/🦀️.rs` references it. The aggregate, the twins (`🟦️.ts`, `🦀️.rs`, `🛰️.proto`, `🔗️.graphql`) and `🏛️load-case/🦀️.rs` do not mention it. The git index also stages deletions and a text-io edit that remove precautions and `change-footing-interface`, while the working tree still has both. The en1997 mutation files were being edited by someone else while I worked. I did not touch the en1997 aggregate, to avoid colliding with that work. The other 14 artifacts pass. The 7 further "errored" scenarios in the run are the case runner stopping after the first failing outline row. Once the leaf is either wired through the aggregate and its generated twins or removed, the file passes.

## 2. demo-referential-integrity

Reproduced with a scratch runner over all 2809 laws. One failure: `📇️iso16757` `🧮️replace-part-number-rule` flagged `functionId: "partno"` as a dangling row reference. It names a script function of the part-number rule, not a row of the document. Fix: exempted `functionId` for iso16757 in `catalogueKeys` and updated the docstring of `🔗️demo-referential-integrity/🟦️.ts`. All 2809 laws pass.

## 3. `test-file.vitest.config-invalid` for the cad project

`readTestFileVitestOwnersV1` (`🔬️test-file/🧪️vitest/🟦️.ts`) searches foreign Vitest projects for a file that does not import `bun:test`, and refuses if none owns it while a config failed to load. This is intentional: a broken config might own the file. The real fault was the cad config itself: `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts` statically imports `readSpatialSessionHandoffV1` from `🔮️spatial-kernel/🧠️semio/📦️publication/🟦️.ts`, which statically imported `@semio-tech/s-spatial-kernel-semio-session-ts`, which imports `@semio-tech/s-spatial-kernel-semio-session`. That package only has an entry after the `wasm` target ran. Loading the config therefore needed a built wasm package (`ERR_RESOLVE_PACKAGE_ENTRY_FAIL`).

Fix: `openOwnedSpatialSessionV1` now loads `requireBrowserGeometrySessionV1` with a dynamic `import` inside the function (its only user), so reading the handoff never needs the wasm package. No change to test-file was needed; the foreign-config check stays strict. Regression assertion added to `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/📦️publication/🟦️.test.ts`: the publication module has no static import of the session package (5 pass).

An earlier ticket (`CLEAR-WORKFLEET-BLOCKERS`) had applied the same fix, but the working tree had reverted it.

Not covered: `🧰️law-harness`, `🪪️document-contract` and similar script files are still refused, now with "No rule ... gives a runner" (no runner imports), a different and intended refusal. A `script-test` rule that an earlier ticket describes is not present in `🔬️test-file/🔣️.json`.

## Verification

- `repo test-file -- <insert-bindings, mutation-aggregate, sparse-patch, demo-referential-integrity>` (all four `🟦️.ts` in one batch): no refusal. 3 passed (insert-bindings 3 scenarios, sparse-patch 1, demo-referential-integrity 1), 1 failed (mutation-aggregate, EN1997 only, see above).
- `repo test-file` on the publication test: 5 pass.
- Dry run of `🧰️law-harness` and `🪪️document-contract` passes config loading (no `vitest.config-invalid`).
- Snapshot note: the first runs failed on a stale copy of `📦️packages/🟦️typescript/.../🔁️detach/🟦️.ts` in the lane view; it was transient and cleared with later runs.
