# Declared-engine preflight, lock tests, ledger test, typecheck

All paths are below `🧰️framework/🛍️products` unless they start with `✏️s`. Logs are in `🗑️generated/` of this ticket (`t1`..`t15`, `tc1`).

## 1. Declared-engine serve preflight
Root cause: `frameworkOsEngineFacetV1` only knew `renderer` and `play`, so every variant without a Puzzle factory (generation3d included) required surface, editor and node-graph. The Flow browser package was never an input of a serve (only of a build), so it was never preflighted. Note that the playground catalog row `engines` is the list of source-side engines (cad geometry, flow, ...); it is `[]` for nearly all rows and cannot carry this declaration, so the declaration lives in the dev contribution of the variant.

Changes (schema first):
- `💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🔣️.json` and `🟦️.ts`: new optional `engineFacet` (const `none`) and `flow` (boolean). `engineFacet: none` together with browser session factories is refused.
- `…/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🧬️schema/🔣️.json` and `🟦️.ts`: facet enum gains `none`; `frameworkOsEngineDeliveriesV1` and `frameworkOsEngineSourceOwnersV1` answer `[]` for `none`; `frameworkOsEngineFacetV1(factories, declared?)` returns `none` for a declared `none`.
- `…/📥️artifacts/🧬️schema/🔣️.json` and `🟦️.ts`: selection gains optional `flow`; the Flow browser package request is a serve input when `flow` is true (a build always has it).
- `…/♻️activation/🌐️serve/🏭️producers/🟦️.ts`: the producer of the Flow package is scheduled when `flow` is true. Producer `flow` (`semio-framework-os-flow-browser-package:wasm`) added in `💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/` (producers json, schema, en/de text).
- `…/🏗️builder/🌐️vite/🟦️.ts`: option `engineFacet` is shared with the same facet function, so the Vite builder and the preflight agree.
- `…/♻️activation/🌐️serve/🟦️.ts`, `🦑️repo/…/🎛️commands/🛠️dev/🎮️playground/🟦️.ts`: pass `contribution?.engineFacet` and, for the serve inputs and producers, `flow:contribution?.flow===true`.
- `🦑️repo/…/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs`: the dev target no longer depends on the three renderer wasm targets for a `none` variant, and depends on the Flow `wasm` target when `flow` is declared.
- `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural`: `🧬️schema/🔣️.json` declares `engineFacet: none` and `flow: true`; the Vite config passes `engineFacet`. (generation2d shares this owner, so it gets the same declaration.)
- Fixtures by hand: `📥️artifacts/🧪️tests/🔣️.json` has three new cases (serve none, serve none + flow, serve renderer + flow) and one new invalid row (`flow: "yes"`).
- Tests: in `📥️artifacts/🧪️tests/🟦️.ts` two new tests (facet function, deliveries, source owners, producer targets, contribution parser, the procedural declaration, the serve source passes facet and flow); the source-text assertions for the changed call sites were updated.

Results (`repo test-file`, one at a time):
- `…/📥️artifacts/🧪️tests/🟦️.ts`: 40 pass, 7 fail. My two new tests and the updated inference test pass. The 7 failures are not caused by this change: wgpu server `📜️script.ts` passes `artifactInputs` as a shorthand, the budget `📂️paths` file imports something the test forbids, a missing "ticket fixture sink", and four more in the same file that do not touch these modules. The callers test stops at the wgpu row, so its serve row was checked instead by my new source test.
- `…/🧑‍💻dev/🏗️builder/🌐️vite/🧪️tests/🟦️.ts`: 2 pass.
- `…/🧑‍💻dev/♻️activation/🌐️serve/🧪️tests/🟦️.ts`: 2 pass, 1 fail (`received serve keeps cut channels…` expects the text `if(received)throw Error("Prepared cut activation receipt required")` in the serve source; not touched by me, fails on the live source as well).
- `…/🧑‍💻dev/🧪️tests/🧩️contribution/🟦️.ts` (vitest): 3 pass, 1 fail (a `node` child process refuses TypeScript parameter properties in an interruption module; unrelated).
- `…/🧾️produced-outputs/🧪️tests/🟦️.ts`: NOT VERIFIED. The runner skips it (condition `tracked-checkout`: it reads `git ls-files`). I checked by hand that `semio-framework-os-flow-browser-package` has a `wasm` target, which is what that test asserts.

## 2. Old lock tests
`🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🟦️.ts`. Cause: the 7 corpus cases spawn the real Cargo through `registeredToolExecutableV1("cargo")`, whose root is found from the working directory (or `SEMIO_WORKSPACE_ROOT`), and the offline-refusal test read `process.cwd()/📋️project.json`. That is 8 tests that depend on where the process was started. `repo test-file` always starts at the repository root, so they pass there and fail for a direct run in another directory. Fix: one `workspace` constant derived from `import.meta.dir`, used for the tool root and the project file.
- Before and after the fix `repo test-file` passes (18 pass) because the runner normalizes the cwd; I could not run `bun test` directly (no `bun` on PATH on this host), so the failing direct run was not reproduced, the diagnosis comes from the code.
- Result after fix: lock `🧪️tests/🟦️.ts` 18 pass, 0 fail; `📸️immutable` 1 pass; `🖨️printer` 1 pass.

## 3. Ledger test
`🦑️repo/…/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📐️layout` (`reconcileProductsChargeV1` is private; it is exercised through `openRepositoryProductsLayoutV1`). The memory-model test `🧪️tests/📐️layout/🟦️.ts` had a stale case: a ledger with a second row used to be refused ("cannot admit disjoint layout"), now it is reconciled. Updated by hand:
- `extra-ledger`: products row plus a persistent-state row, charge larger than policy, is rebudgeted, not refused.
- new `regrow-ledger`: same ledger, charge smaller than policy, goes through `regrowNativeStorageAllocationV1` exactly once (counted), the journal is re-quoted and the receipt is rewritten; the reopen is a no-op.
- new `crowded-ledger`: three rows are still refused with "Current products ledger cannot admit disjoint layout".
- Corpus (`🔣️.json`) and its schema (`🧬️schema.json`, 12 rows) updated.
- Result: the memory-model test passes (all 12 cases). The file's other test (`ordinary store maintenance… share canonical pre-layout opening`) fails: it expects 3 calls of `openRepositoryCachePartitionV1` in `🏪️store/🟦️.ts` and finds 1; the store file is being rewritten by someone else, not by me.

## 4. Typecheck of the cache-gc directories
NOT COMPLETED, blocked by the memory gate, not by a type error. The directories (from the cache-gc note): `🏗️build/🧹️cache-gc`, `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc`, `🏗️build/🌡️host-capacity`, all under `🦑️repo/🔨️modules/📚️library`.
- `repo typecheck --no-importers 🏗️build/🧹️cache-gc` (45 files, project `library`) was started with a 3300 s timeout. It sat 12 minutes in `[capacity] waiting for exec: not enough free memory (need 3307 MB; spare between 168 and 1074 MB)` with swap at 5.0 of 6.1 GB, so the compiler never started. I stopped it (exit 130) rather than force a smaller `--memory`, because that would risk exhausting the host while the native rebuild runs. The other two directories were not started.
- Not verified, therefore: no type error was found or fixed. Rerun when the rebuild ends:
  `repo typecheck --no-importers <dir>` for each of the three directories, then for the files changed in this report (the contribution schema, engines, artifacts, producers, serve, playground, lock test, layout test).

## Not done / open
- No typecheck of my own edits (same memory gate).
- The failures named above in the artifacts, serve, contribution and store tests predate or are independent of this change.

## 5. Leftover failures fixed at the root (second round)
All reruns via `repo test-file`, one at a time; logs `🗑️generated/t20`..`t26`. No cargo, browser or typecheck was run.

Artifacts test `🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/🟦️.ts`: 47 pass, 0 fail (was 40/7). Each failure was a stale test; the source was right:
- Callers test: the wgpu server script derives its inputs (`inputs` then a path-mapped `artifactInputs`) because it must rewrite paths for a held source cut. The test now accepts the shorthand and then checks the caller's whole source for `frameworkOsViteArtifactInputsV1(`, `engines:"none"` and `command:"serve"`.
- Products-root DATA test: the resolver imports the bilingual text catalog (`📖️texts`), which is pure DATA, so it is allowed; machine-state is now a leaf that uses Node built-ins (its image-mounted guard reads the disk), so the test demands "only `node:` built-ins and JSON", still no repository owner import.
- Stage facet test: the driver stage publishes through `publishComponentModelEvidenceV1`; the test names it.
- Model request test: the budget is the complete roster including the descriptor pack: 9 files for prototype, 8 for release. That agrees with the owned `📏️file-budget` case of the model contract, which states the pack is part of the roster.
- Two inventory tests needed `SEMIO_TICKET_DIR`, which the runner does not set. They now write below `SEMIO_TEST_ARTIFACT_DIR` (else the ticket's generated folder) through one `sink()` helper.
- Browser codegen test: the script now has two `captureOwnedProcess` calls (the Bun version probe and the codegen). The test asserts the budget, deadline and owner chain for both.

Serve test `♻️activation/🌐️serve/🧪️tests/🟦️.ts`: 3 pass. The source is right: a serve now refuses with `if (received || existingOnly) throw Error("Published activation receipt required")` (the `existingOnly` path is newer than the old text). The test expects that line.

Contribution vitest `🧪️tests/🧩️contribution/🟦️.ts`: 4 pass. The child `node` imports the selection module, which pulls in the build-observation barrel, and that reaches TypeScript with constructor parameter properties (271 files in the framework use them; Bun runs them). Converting them is the wrong fix. The runner is fixed instead: the child starts with `--experimental-transform-types` (Node 24). (I tried a parameter-property rewrite of one file first and reverted it.)

Memory-model test `…/📥️opening/🧪️tests/📐️layout/🟦️.ts`: 3 pass. The store now opens a graph image through one shared helper `openRepositoryCacheStoreImageV1` (it adds the graph format check and rebuild) and other partitions directly. The test asserts exactly that: 2 direct `openRepositoryCachePartitionV1(workspace,id,` opens (the helper and the maintenance path), 2 helper callers.

Still not verified: `🧾️produced-outputs/🧪️tests/🟦️.ts` (the runner skips it, condition `tracked-checkout`), and everything that needs the typecheck.
