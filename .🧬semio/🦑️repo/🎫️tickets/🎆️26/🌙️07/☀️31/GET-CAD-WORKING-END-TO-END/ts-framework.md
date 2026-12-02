# 🧰 ts-framework: the 63 framework and OS typecheck diagnostics of the cad scope

Source: `ts-2026-11-30.md` section "Typecheck diagnostics outside the cad scope", log `🗑️generated/ts-typecheck-3500.log` (63 diagnostics: TS2305 19, TS18046 13, TS2459 10, TS2307 7, TS2345 4, TS2322 3, TS2353 3, TS2339 2, TS2367 1, TS7006 1).

## Status

- Final `repo typecheck --local --json --all-errors -- ✏️s/🔌️plugins/📐️cad ✏️s/🧑‍💻dev/🎭️variants/📐️cad` (run 11, `🗑️generated/ts-framework-typecheck-11.log`, after the peers' request-identity and window-engagement changes): `passed`, 0 errors, 0 drift. Earlier: run 6 passed; run 7 failed with 2 diagnostics (generated manifest older than its Rust source: `WindowEngagementUtilityRequest`, `requestedUtility`), which a peer's regeneration cleared.
- Typecheck unit tests through `repo test-file` after all edits (`ts-framework-final-tests9.log`): 1 file, all pass, 0 skipped; request and timing-ledger tests: pass; declaration drift law: pass after adding `settleFailureMirrorV1` to `🏡️resident/🏛️service/🧯️failure/🟨️.d.mts` (a peer's export).
- Coordinator items: disk-watermark tests: 27 pass via `repo test-file` (the runner binds python, my bare `bun test` did not); warden: `MOUNTED_BUDGET_MS=30000` declared per test, 79 pass.

## Staleness of generated outputs (added after the coordinator's follow-ups)

`repo typecheck` (with the `produceInputs` port, i.e. from the CLI) now also keeps existing generated outputs fresh:

1. Per project group it asks the compiler for its file list (`tsc --listFilesOnly`, the new `listOnly` request flag) and keeps the generator contracts whose output root holds a file the program reads (`typecheckProgramOutputsV1`).
2. For those it compares the oldest output file with the newest input. Inputs are the declared `inputPatterns` plus, for a cargo-owned generator, the exact module file set of its crate and its whole path-dependency closure (`cargoGeneratorSourcesV1`, from the build graph's `nativeDependencyRoots` and `cargoSourceInputs`), so sources a crate pulls in from outside its folder count; the real manifest generator is tested to include `🤝️window-engagement/🦀️.rs`. The taxonomy declaration was not widened by hand.
3. A stale output's owner target is run (the owner's cache decides whether anything is regenerated); the newest input time is recorded per target in `generated-asked.json` of the typecheck cache, so an owner is not asked again until an input moves.
4. The refresh is best effort: if the owner cannot run (the graph service timed out after 3600 s in run 11), a warning in en/de is printed and the check goes on against what exists. Missing outputs stay fatal.
5. Fallback kept: after a failing compile, owners of generated outputs that the failing sources import directly are asked once (`typecheckImportedOwnersV1`).

Limits seen in runs 9 to 11: the mtime comparison flags 11 outputs of the cad program as older than their inputs (mtime moves without content changing), and each ask costs a graph-service round trip; on this host the first ask timed out at 3600 s, so run 11 took over an hour before it compiled. A content hash of the inputs recorded at generation time would remove that cost; not done.

## Second wave (the 9 that appeared once the compile reached further, run 5)

| Diagnostic | Root cause | Fix |
| --- | --- | --- |
| TS2305 `OperationRevealDelayBoundsV1` (interpreter-and-shell) | The public SDK entry `📦️packages/🟦️typescript/🔨️modules/.../🎚️UiPreferences/🟦️.ts` re-exported only `UiPreferenceVocabularyV1` (this was also one of the original 63) | re-export added |
| TS2345 cargo launcher | `cargoTimingLedgerRowV1` took digests, the launcher and the request tests use the identity name | the ledger row takes and writes the identity string (`request`) |
| TS2367 disk-watermark | `level==="ok"` tested after the early return for `ok` | removed the dead test |
| TS7016 + 4 TS7006 moved-scope | `👁️observation/📂️source-names/🟨️.mjs` had no declaration | new `🟨️.d.mts` for its four exports |
| TS2339 `Worker.unref` store-access | Bun's `Worker.unref` is not in the DOM type | `Worker & Readonly<{unref():void}>` |

Also fixed after run 4: producing inside the typecheck's source snapshot failed (`repo run` cannot run in the partial snapshot, and the snapshot has no `.🧾️store` record), so the command now runs producers from `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` without the snapshot variables and reads the target record from the live checkout (`liveRoot` port).

## Root causes and fixes

| Diagnostics | Root cause | Fix |
| --- | --- | --- |
| 19 TS2305/TS2459 in `🧰️framework/📦️packages/🟦️typescript/🐚️shell/🟦️.ts`, 2 TS2307 + 1 TS2322 in `🧰️framework/🔨️modules/🐚️shell/🟦️.ts` | The shell module re-exports `./🤖️generated/🟦️.js`, the mirror of the owned shell schema; the mirror was not produced in this checkout, so every re-exported type was missing and the `never` of line 553 followed | Produced the mirror through its owner (`@semio-tech/framework-os-shell-rs:typegen`, the cargo export test `schema::tests::exports_typescript_bindings` with `SEMIO_TYPEGEN_OUT`), 1 test passed; file `🧰️framework/🔨️modules/🐚️shell/🤖️generated/🟦️.ts` (ignored output root of the generator contract `shell-typegen`) |
| 1 TS2307 `✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🟦️.ts` | `🤖️generated/stdio-format-claims.json` not produced | Produced by the owner generator `stdioFormatClaimsTextV1` of `@semio-tech/s-dev-composition:generate-stdio-format-claims` (13183 bytes) |
| 4 TS2307 `🪝️host-ports/🕸️wasm-bindings/🟦️.ts` (`@semio-tech/framework-surface-rs`, `framework-editor-rs`, `flow-core`, `flow-core/🌐️flow-browser.js`) | The wasm packages are built outputs; flow-core and its browser entry are not even linked in `node_modules` (the build graph reads them through `wasmPackageSourceV1.compileOutputs`, plain `tsc` does not) | See "typecheck produces its generated inputs" below; built surface and editor natively (cargo cdylib wasm32 + wasm-bindgen, the two steps of the owner target), flow through `repo run semio-framework-os-flow-browser-package:wasm` (published to the repo store `.cache/b/p/m/browser/prototype/flow`, 9 files, record `.🧾️store/wasm.json`) |
| 13 TS18046 `input-funnel/🚀️program-dispatch` | `let response: Awaited<ReturnType<typeof invokeProgramInputV1>>`: the function is generic, so the type was `unknown` | `Awaited<ReturnType<typeof plugin.handleAction>>`, the real result type, no assertion |
| 3 TS2353/TS2339 and 2 TS2345 (`operationRevealDelay`) | The setting existed in data (`🌐️i18n/⚙️configuration`), the settings panel and the host ports, but not in the schema type `UiTranslationSchema` (`ui.settings.tab.operationRevealDelay` and `.description` are not keys) and `useCoreState` did not return the value | `UiTranslationSchema` declares `operationRevealDelay: UiLabelValue & {description: UiLabelValue}`; `DeepUiTranslationKeys` adds `${Prefix}.description` for a leaf that carries a description; `🔶️core` destructures and returns `operationRevealDelay` |
| 1 TS2322 `🎚️config/🧬️schema` | JSON widened `anyOf[0]` to a union with optional bounds | `UI_OPERATION_REVEAL_DELAY_V1` finds the integer branch and throws when the schema declares no range (no assertion) |
| 1 TS2322 `🏔️ceiling` | JSON widened `enforcement` to `string` | `unitCeiling as CompileBudgetPolicyV1` (the schema `const` is validated against the same definition) |
| 1 TS2345 `🪪️peak-profile` | `rendered.plan.target.lto` is `"off"|"thin"|false`, `unitHistoryProfileV1` took `string` | `unitHistoryProfileV1(profile, lto: string | false)`; the key stays `+lto-false` as before |
| 1 TS2345 `🎫️gate` | `waitingUnreachable` is in the message catalogue and schema but not in the key union of `formatHostCapacityV1` | key added to the union |
| 1 TS2367 `🛡️warden` | `severe` already contains `pressure===2`; narrowing made the second test impossible | removed the redundant `pressure===2` from the `base` level (same logic) |
| 1 TS7006 `scroll-container-resolution` test | callback parameter of an `any` kit | typed `Readonly<{key:string}>` |
| 1 TS2339 `🧹️disk-watermark/🔌️real` | `DiskWatermarkRunRequestV1` lacks `environment`, the controller passes it (grow target) | `environment?: Readonly<Record<string,string>>` in the request type |
| 1 TS2353 `🛰️plan` | `settled` accepted by `requestPlanV1` at runtime, absent in `🏡️resident/🚪️client/🛰️plan/🟨️.d.mts` | declared `settled?: () => string | undefined | Promise<string | undefined>` |

## `repo typecheck` produces its generated inputs (zero-touch)

- New module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏭️generated-inputs/🟦️.ts`. After the compile it reads the TS2307 diagnostics, finds the owner of each missing input (a relative import under an output root of a taxonomy `generatorContracts` row, or a package specifier of a `wasmPackageSourceV1.compileOutputs` declaration of a project), runs the owners' targets through the new port `produceInputs` (CLI: `repo run <target>` in the checkout, progress on stderr, cancellable), maps the wasm specifiers to the declaration file of the build (checkout bindings, else the store directories named by the target's `.🧾️store/<target>.json`) through compiler `paths` of the generated configuration, and compiles once more.
- Policy `producerRoots` (schema updated), texts `progress.generate` and `generate.failed` in en and de, `produceTypecheckInputsV1` in the command.
- Tests (3 new in `🧪️tests/🟦️.ts`): owner resolution on a fixture, owners of the real shell, stdio, surface, editor and flow imports from the real taxonomy and project declarations, and the run that produces and recompiles (also the typed refusal when a producer fails).

## Runs

| Run | Result |
| --- | --- |
| `repo typecheck` cad scope, run 6 | passed, 0 errors, 0 drift |
| typecheck unit tests (3 new generated-input tests among them), bun, before the live-root change | 9 pass, 0 fail |
| typecheck, cargo request and timing ledger tests through `repo test-file` after all edits | `🗑️generated/ts-framework-final-tests.log` (see the end of this file) |
| warden tests through `repo test-file` | 79 pass, 0 fail, 0 skipped |
| disk-watermark tests through `repo test-file` | 27 pass, 0 fail, 0 skipped |
| shell typegen cargo test | 1 passed |
| stdio claims, surface, editor | native fallback after the repo graph read stalled (20 to 35 minutes); flow through `repo run ...:wasm` |

## Files changed

Source: `🏗️build/🌡️host-capacity/🎫️gate`-side `📏️decision/🟦️.ts`, `🛡️warden/🟦️.ts`, `🧹️disk-watermark/🎛️controller/🟦️.ts`, `🎟️admission/🏔️ceiling/🟦️.ts`, `🎟️admission/🟦️.ts` (all under `🧰️framework/🔨️modules/🏃️process/...`), `🏡️resident/🚪️client/🛰️plan/🟨️.d.mts`, `🎚️config/🧬️schema/🟦️.ts`, `🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`, `🏛️ShellHost/🔶️core/🟦️.tsx`, `🚀️program-dispatch/🟦️.ts`, `scroll-container-resolution/🟦️.tsx`, and in `🔬️typecheck`: `🟦️.ts`, `🏭️generated-inputs/🟦️.ts` (new), `⌨️command/🟦️.ts`, `🧱️warden tests` (`MOUNTED_BUDGET_MS`), `🦀️cargo/⏱️timing/🟦️.ts`, `👁️observation/📂️source-names/🟨️.d.mts` (new), `🔌️store-access/🟦️.ts`, `📦️packages/🟦️typescript/.../🎚️UiPreferences/🟦️.ts`, `📖️texts/🔣️.json`, `🔣️.json`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`.
Produced and ignored (not committed): `🔨️modules/🐚️shell/🤖️generated/🟦️.ts`, `✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🤖️generated/stdio-format-claims.json`, `🗺️surface/📦️packages/🦀️rust/🕸️bindings/*`, `✍️editor/📦️packages/🦀️rust/pkg/*`, the flow store product.
Ticket scripts: `ts-framework-generate.sh`, `ts-framework-wasm-native.sh`, `ts-framework-stdio-native.ts`.

## Open

- Generated inputs are ignored outputs: a fresh checkout still needs the owners to run once; `repo typecheck` does it through the new port, but the producer path for surface and editor was exercised natively, not through `repo run`, because of the graph read time.
- The generator `repo run` path through the graph service is far slower than the work itself on this host (graph slice reads of 20 to 35 minutes while other agents edit); the native fallbacks use the owners' own generator functions and commands.
- I stopped my own queued waiters by pid or by their unique command line; no other process was touched.
