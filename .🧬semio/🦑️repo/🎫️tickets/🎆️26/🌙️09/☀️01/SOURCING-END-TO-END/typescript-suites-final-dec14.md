# TypeScript suites of Sourcing, final, 2026-12-14

Route: native bun 1.4.2 from the semio runtime cache (same fallback as `typescript-suites-dec14.md`; `repo test-file` was not retried). Run per test directory, except `🌎️hub/🧩️compositions/🪵️sourcing/🧪️tests/🟦️.ts` which reads `process.cwd()` and needs the repo root. Runner: `$T/🗑️generated/ts-final-run.sh`.

## Per-file result (before = earlier report or first run of this session; after = final)
| file | before | after |
| --- | --- | --- |
| `✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🟦️.ts` | 3/0 | 3/0 |
| `🌎️hub/🧩️compositions/🪵️sourcing/🧪️tests/🟦️.ts` (from repo root) | 2/0 | 2/0 |
| sourcing `demo` example | 1/0 | 1/0 |
| sourcing `demo-session` example | 1/0 | 1/0 |
| sourcing `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` | not in report | 49/0 |
| sourcing `rust-package-commands`, `document-contract` | module-only scripts (0 tests, run by repo scripts) | unchanged, no bun tests |
| `🌎️hub/🎛️commands/🏷️trusted-catalog/🧩️retained-preflight/🧪️tests/🟦️.test.ts` | 2/0 | 2/0 |
| `...🛠️dev/🌱️birth/🧪️tests/sourcing-retained.test.ts` | 1/0 | 1/0 |
| `...♻️activation/🪪️instance/🧪️tests/sourcing-paths`, `sourcing-verify`, `compact-stage` | 2/0, 1/0, 3/0 | 2/0, 1/0, 3/0 |
| `...♻️activation/📸️prepared/🧪️tests/sourcing-activation`, `held-policy` | 1/0, 2/0 | 1/0, 2/0 |
| `...♻️activation/📸️prepared/🧪️tests/retained-reuse.test.ts` | 0/1 | 1/0 |
| `...🎮️playground/📸️prepared/🧪️tests/sourcing-selection.test.ts` | 0/1 (load error), 1/0 on first run today | 1/0 |
| `...🎮️playground/📸️prepared/🧪️tests/emitter-pin`, `🧮️passes/🧪️tests/required-routing` | pass | pass |
| `...🏁️completion/🧪️tests/completion-group`, `group-routing`, `completion-roster`, `retained-emitter-pin` | pass | pass (1/0, 1/0, 2/0, 1/0) |
| `...🧾️receipt/🧪️tests/roster.test.ts` | pass | 1/0 |
| `🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🧪️tests/🧩️extensions/🟦️.test.ts` | 0/1 | 1/0 |
| `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️integration/🟦️.ts` | 7/3 | 10/0 |
| bootstrap neighbours checked after the merge (`provenance/🧪️tests/🟦️.ts`, `singleton-selection`, `source-binding`) | not run | 1/0 each |

## Causes and fixes
1. `retained-reuse` (production behind): `📸️prepared/🟦️.ts` and `🏁️completion/👓️reading/🟦️.ts` had lost the retained-reuse feature. Lost copies had it:
   - `.cache/f/lost/1797049995561-000000-g1-server/<activation>/📸️prepared/🟦️.ts`: `reuse` flag, extension publication byte/identity verification, extra requests (preview2, shard, 3 extensions = 5), `requireSharedEmitterPin`. It also contained the live `preparedActivationCompleteV1` check, so it replaced the live file whole (live had no unique content; backup in the scratchpad).
   - `.cache/f/lost/1796955357216-000033-g1-server/<completion>/👓️reading/🟦️.ts`: merged into live by four exact edits (`options` parameter, `artifacts` third body argument, shared-pin check, `additionalRequests`). Live kept its newer `Item` type.
   - Test update to the new contract: `retained-reuse.test.ts` now provides the real `preparedActivationCompleteV1` port, as `sourcing-activation.test.ts` does (production added the held-policy check after the test was written).
2. `bootstrap-selection/🧩️extensions`: `trustedBootstrapExpandExtensionRowsV1`, `trustedBootstrapExpandExtensionsV1`, `trustedBootstrapValidatePackageRoleV1`, `extensionOf` and the extension guard in the no-artifact-kind finding were only in lost copy `1796965389294-000123-g1-server` (live was a strict subset). Replaced the live file by it; the claims file needed the matching optional `role` (lost copy `1796965389294-000122-g1-server`), merged by two edits.
3. `catalog/🧩️integration` (3 failures, now 4 root causes, all production moved on):
   - Source census: `📤️dist` (gitignored build output, stale symlink in norm) is now excluded like `dist`; the Cargo manifest count (about 5400) and entry count (about 331k) exceeded the fixture bounds 4096 / 262144, raised to 16384 / 1048576 in the schema and fixture.
   - `demonstrator.dependsOn` is now `cad, gis, procedural, process, puzzle, sourcing` in its committed Cargo metadata and the generated catalog; test expectation updated.
   - Fixture drift: target `stdio-text`, variants `stdio-idml`, `stdio-ifc-4x3` added to `installedTargetIds` / `installedVariants` (matches generated `🎠️playgrounds.json`).
   - Forms: the procedural extension (`on-artifact-kind` activation) is deliberately deferred, not boot-planned; the test now asserts it is in `deferredPluginEntries` and that its `onDemandActivationClosure` orders its dependencies first.

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🧪️tests/retained-reuse.test.ts`
- `🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts`
- `🌎️hub/🏗️bootstrap/🧾️provenance/🧮️bootstrap-claims/🟦️.ts`
- `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️scope/🟦️.ts`, `🧩️integration/🟦️.ts`, `🧫️fixtures/🔣️.json`, and `🧬️schema/🔣️.json`

## Open (not Sourcing, no source anywhere, not guessed)
- `...🏁️completion/🧪️tests/retained-browser.test.ts` and `factory-consumer.test.ts` (0/1 each), `...♻️activation/📸️prepared/🧪️tests/factory-route.test.ts` and `factory-activation.test.ts` (0/1 each): they need `withRetainedBrowserCompletionsV1`, `requirePreparedFactoryCompletionV1` and `preparedFactoryVerdictsV1`. No live or lost copy has them (not in git HEAD either). `🤝️successor/🟦️.ts` already imports `withRetainedBrowserCompletionsV1` from the reading module, so that import is broken at load until the BIM retained-reader/factory work lands.
- Rust/TS disagreement for the demonstrator: `🪪️manifest/🎪️demonstrator/🦀️.rs` and its `standalone-parity` Rust test still say dependencies are `process, sourcing`, while Cargo metadata and the catalog say six. Rust owner to settle.
- Typecheck still not run (memory pressure, see earlier report). Native cargo not run.
- Temporary debug scripts were deleted; summary log: `$T/🗑️generated/ts-final-summary.log`.
