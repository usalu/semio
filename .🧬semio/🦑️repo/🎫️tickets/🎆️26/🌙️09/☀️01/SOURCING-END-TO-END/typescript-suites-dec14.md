# TypeScript suites of Sourcing, 2026-12-14

Route: `repo test-file` queued behind the shared snapshot for ~9 min, then failed with "capacity ledger row of the newer format 9 (repo executable reads 8)". Fell back to native bun 1.4.2 from the semio runtime cache (`~/Library/Caches/semio/runtimes/bun/...`), run from each test's directory; tests needing `SEMIO_TEST_ARTIFACT_DIR` ran with a short dir (`/Users/ueli/t/ts-art`, the instance tests bound path length).

## Results (native bun)
| file | pass / fail |
| --- | --- |
| `✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🟦️.ts` | 3 / 0 |
| `🌎️hub/🧩️compositions/🪵️sourcing/🧪️tests/🟦️.ts` | 2 / 0 (was 1 / 1) |
| sourcing artifact `demo-session` + `demo` examples, `rust-package-commands` (package script list) | 2 / 0 |
| `🌎️hub/🎛️commands/🏷️trusted-catalog/🧩️retained-preflight/🧪️tests/🟦️.test.ts` | 2 / 0 |
| `...🛠️dev/🌱️birth/🧪️tests/sourcing-retained.test.ts` | 1 / 0 |
| `...♻️activation/🪪️instance/🧪️tests/sourcing-paths / sourcing-verify / compact-stage` | 2+1+3 pass / 0 |
| `...♻️activation/📸️prepared/🧪️tests/sourcing-activation, held-policy` | 1 / 0, 2 / 0 (held-policy was 1 / 1) |
| playground `emitter-pin`, `required-routing`; completion-group/roster/group-routing; vite `hub-source` | all pass |
| `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️integration/🟦️.ts` | 7 / 3 |
| `...♻️activation/📸️prepared/🧪️tests/retained-reuse.test.ts` | 0 / 1 |
| `...🎮️playground/📸️prepared/🧪️tests/sourcing-selection.test.ts` | 0 / 1 (suite load error) |
| `🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🧪️tests/🧩️extensions/🟦️.test.ts` | 0 / 1 |

`✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing` has no test files. Other files merely naming sourcing (renderer table-host, wgpu server, warden, kernel, repo cargo/sealed ...) were not run: not sourcing suites.

## Fixes
1. Hub Sourcing workspace split (test "Sourcing members own a separate workspace and Hub excludes it"):
   - `🌎️hub/🧩️compositions/🪵️sourcing/{📦️packages,🧩️component/📦️packages,🗃️apps/✏️sourcing-editor/📦️packages,🗃️apps/👁️sourcing-viewer/📦️packages}/🦀️rust/Cargo.toml`: `package.workspace` pointed to the Hub workspace; now points to the Sourcing workspace root (`../..`, `../../..`, `../../../..`).
   - `🌎️hub/Cargo.toml`: removed the four `🧩️compositions/🪵️sourcing/...` members and the two `semio-hub-sourcing-{editor,viewer}-app` workspace dependencies (the child is already in `exclude`; the demonstrator uses a path dependency to the sourcing crate, unaffected).
   - Hub `Cargo.lock` may still list these members: cargo work is owned by the Rust agent (not run here).
2. `...♻️activation/📸️prepared/🧬️held-policy.json`: added `draw` to `completeBootVariants` and `completeCurrentVariants`; the fixture and SQL oracle in `held-policy.test.ts` already treat draw as strict.

## Open
- `catalog/🧩️integration` (3): (a) source census asserts no symlinks and finds `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/dist` and `📤️dist/prototype` (norm owner); (b) boot-plan list contains an extra `stdio-text` variant (new variant, fixture not updated); (c) forms fixture expects `playbook-module-procedural`. None concern Sourcing.
- `retained-reuse.test.ts`: test mock expects `withPreparedBrowserCompletionsV1(..., options)` with `requireSharedEmitterPin` and 5 `additionalRequests`; production `📸️prepared/🟦️.ts` still calls it without options. Part of the shared descriptor-emitter pin refactor in flight (the test file is newer than production); not guessed at.
- `sourcing-selection.test.ts`: `🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts` no longer exports `verifyPreparedDescriptorEmitterV1` but `📸️prepared/🟦️.ts` (and `🛠️emitter/🧪️tests/📏️request/prepared-pin.test.ts`) still use it; same refactor, emitter file edited live during this run.
- `bootstrap-selection/🧪️tests/🧩️extensions`: production function `trustedBootstrapExpandExtensionRowsV1` is absent from `🧭️bootstrap-selection/🟦️.ts`; refactor in flight, not Sourcing.
- Typecheck: see below.

## Typecheck (not completed)
- `repo typecheck` of the three scope files (dev-route test, hub test, `📜️script.ts`): run 1 killed by my 280 s timeout, run 2 by 570 s; both spent the time in the capacity queue ("need 4096 MB, 1.5-2.3 GB spare", behind `repo-mcp:install` and `dev playground sourcing`) after a 97 s snapshot clone. No type errors reported; no verdict either.
- Native `tsc -p` (ticket tsconfig listing the three files, 3 GB heap) was SIGTERMed after 21 s (rc 143, host memory pressure; not by me). Not retried to avoid competing with the playground launch.
- Typecheck of the three files therefore remains open; rerun `repo typecheck <3 files>` when memory frees up.

## Logs
`$T/🗑️generated/ts-suites-*.log`, `tsconfig.sourcing.json`, `dbg-ws.ts` (kept for the owner of the generated folder).
