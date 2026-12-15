# sonnet-host-guest-fix

## 1. The missing export is already implemented (no importer fix needed)

- The importer `🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🏁️host/🟦️.ts` is correct. It needs `hostGuestContractRowsV1`, `hostGuestContractRowsIdentityV1` and `readHostGuestContractIdentityV1` to judge the contract rows it read once.
- The working tree of `🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts` already carried both exports (written by an earlier lane, see `☀️26/SEMIO-MCP-WORKING-END-TO-END/🔗️link-fixes-2026-12-12.md` item 8). HEAD does not have them, so HEAD still fails until the archivist commits.
- Remaining defect found and fixed: `hostGuestContractRowsV1` returned rows in `readdir` order, but the host compares two row sets with `JSON.stringify`, and `readdir` order is filesystem dependent (APFS sorted, ext4 not). It now returns rows ordered by `orderedCargoProvenanceRowsV1` (NUL-joined UTF-8 bytes), the same order the digest uses.
- Test (`🧪️tests/🟦️.ts` in the contract module): rows are in digest order, are 64-hex digests, `hostGuestContractRowsIdentityV1(rows)` equals `hostGuestContractIdentityV1(root)` and the pinned vector `identity.expected.base` (which the Python oracle also reproduces), and an aborted signal rejects.

## 2. Why `repo test-file` loaded the playground module

Static import chain (found with `bun build --metafile` on `🧪️test/📜️script.ts`):

`🧪️test/📜️script.ts` -> `📦️packages/🟦️typescript/🏃️process/🟦️.ts` -> `🏃️process/🎛️owned-execution/🟦️.ts` -> `🗂️workspaces/🦀️cargo/🟦️.ts` -> `🛠️preparation/🧾️custody/🟦️.ts` -> `🎛️commands/🛠️dev/📸️cut/🟦️.ts` -> `🎮️playground/🤝️successor/🏁️host/🟦️.ts` -> the contract module.

The command registry itself is already lazy (`registerRootCommandsV1`). The eager edge was Cargo preparation custody importing two runtime functions from the dev source cut. Every `repo test`/`test-file` case therefore linked the whole dev cut, so one broken export failed every run in about 1 s.

## 3. Fix

- `custody/🟦️.ts` now owns a small port: `bindRetainedPlaygroundPreparationOverlayPortV1`, plus `requireRetainedPlaygroundPreparationOverlayV1` and `recheckRetainedPlaygroundPreparationOverlayV1` that delegate to the bound authority (and refuse when none is bound). It imports the cut by type only.
- `custody/📸️replay/🟦️.ts` imports those two functions from custody instead of the cut.
- `📸️cut/🟦️.ts` binds its own implementations once at load. A retained bridge can only exist for an overlay the cut issued, so the cut is always loaded before the port is used.
- Another lane concurrently made the cut's import of the host module type-only; that is compatible and independent.
- Result of the static trace after the change, for `🧪️test/📜️script.ts`, `🎛️commands/🧪️test/🟦️.ts` and `🏗️build/🔬️test-file/🏃️run/🟦️.ts`: the host module and the cut are unreachable through static imports (`UNREACHED`).

Note: `repo test-file` runs from a snapshot that only contains tracked files, so a new file (my first attempt at a separate port module) is invisible to it until the archivist commits. The port therefore lives in the existing tracked `custody/🟦️.ts`.

## 4. Tests

- `custody/🧪️tests/retained-bindings.test.ts` (rewritten): the cut binds real functions into the port, the port delegates to a fake authority and is restored, and the restored real authority refuses a missing cut; plus `Bun.build` with `metafile` proves `custody/🟦️.ts` and `📸️replay/🟦️.ts` have no static import edge to `🛠️dev/📸️cut/🟦️.ts`.
- Plain `bun test` of that file: 2 pass. In bare bun the replay tests (`📸️replay/🧪️tests`) fail 6 because they need the repo harness environment; they were not changed by me beyond the import path of the module under test.

## 5. Proof status

- Before the lazy fix, once the contract exports existed, `repo test-file` on the check-pool-memory feature passed (run `20261214T174803512Z-99484-wj9t0d`, 10 pass, exit 0).
- Replay tests fixed (`custody/📸️replay/🧪️tests/🟦️.test.ts`, every assertion kept): they had extracted functions from source text and run them with `new Function`. `retainedCargoRecipeAttemptV1` is an exported generator, so its text kept `export` (`SyntaxError`); tests "retained memo revalidates..." and "memo input mutation..." now import the real export. "retained memo hit..." imports the real `retainedCargoRecipeAttemptV1` as a port and extracts only the non-exported `preparationPlan` with `Bun.Transpiler`. "retained batch retires replay..." extracts `withPreparedCargoDependencyBatchV1` with `Bun.Transpiler` and now injects the ports the refactored source uses (`acquireCargoBatchLeasesV1` replaces the old lease acquisition, and `CargoPreparationExclusiveV1`). "memo input mutation..." injects `refuseWorkspacesV1` into the extracted input check and matches the refusal key `cargo.preparation-custody-changed` instead of the old English sentence, because the refusal is now catalogued. The other two failures were the unset `SEMIO_TEST_ARTIFACT_DIR`.
- Result in bare `bun test` with `SEMIO_TEST_ARTIFACT_DIR` set: replay folder plus retained-bindings, 13 pass, 0 fail. No function needed a new export.
- Harness run, green: `repo test-file` (run `20261214T192801560Z-91979-jblm4u`, exit 0, 4 passed, 0 failed): `custody/🧪️tests/retained-bindings.test.ts` (2 pass), `custody/📸️replay/🧪️tests/🟦️.test.ts` (13 pass), the contract test (7 pass) and the check-pool-memory feature (10 pass, past module loading). `repo test-file` takes files, not folders (a folder gave exit 2), so the replay test file was named explicitly.
- An earlier harness run (`20261214T184720504Z-76077-bxpgnr`) failed the two custody files because another lane concurrently made the custody port functions private and added a rebinding guard to `bindRetainedPlaygroundPreparationOverlayPortV1`, while `📸️replay/🟦️.ts` still imported them. I re-exported `requireRetainedPlaygroundPreparationOverlayV1` and `recheckRetainedPlaygroundPreparationOverlayV1` from custody and changed my binding test to assert the guard ("already bound") and rebind the real authority.

## Files

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/📸️replay/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/retained-bindings.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts`
