# To do right after the next install

- Apply `ports/native-run/native-run-hold.patch` (one policy line; the version before the install would take it as a changed contract and reinstall itself), then compile and test again.

# Left after removing the TypeScript preflight (22.12.)

Done: the TypeScript preflight, its worker (TypeScript and Rust), the kernel `preflight`, the TypeScript remote-cache status module and their references are gone. The shared preflight and remedy cases are checked against Python. Proven before deleting: the installed generation 25dbcf8c ran `preflight` and `remote-cache status` with reads of the five TypeScript files denied.

- Compile and test `semio-framework-repo-preflight` and `semio-framework-repo-cli` (library, entrypoint binary, and the build script that embeds the operation catalogue and the selection schema). Only `rustfmt` has parsed the Rust edits.
- Restart the dashboard daemon on the current generation. The `preflight` of the generations e0a8b1d3 and 8d6e11ef starts the deleted files from the tree and fails.
- `🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts` has no runtime consumer any more; only its own tests import it. Decide whether it stays as the second implementation of the native graph laws.

# Path budget and checkout snapshots (22.12.)

- Path patches, in this order: `ports/windows-short-root` (only with the claim helper of the cache-gc owner, which is not in `ports/cache-gc` yet), `ports/doctor-tests`, `ports/short-capture-names`. Its Rust is uncompiled.
- `ports/short-crate-name` is dropped. The envelope budget passes without it. Do not apply it.
- Open, accepted: path length on Linux and Windows is not measured for a realistic checkout, because the lane move was taken out (see `path-budget.md`).
- The `quiet-wait-deletion` row states its observation mode in the TypeScript test. Move it into the shared topology fixture; its schema is compiled into Rust.
- The warm path of a capture with `step` and `owner` still returns on the receipt alone. No metadata check is cheap enough: on one generation (191142 files, 154456 directories, warm disk cache, load average about 10) reading the ledger took 82 ms, `lstat` of every directory 0.4–0.5 s, `lstat` of every file 1.6–1.9 s, a full verification 65–91 s.

# Native verification of checkout snapshots (22.12.)

- After "install captured": `git apply` `ports/stamp-verify/chain.patch` (it includes and replaces the former wiring patch). It wires two new crates (`📁️filesystem/🚶️stat-walk`, `📸️checkout-snapshot/🔏️stamps`), the private worker `repo --checkout-generation-v1`, receipt version 2 with stamps, and the TypeScript route with its fallback. Sources already lie in the tree, unwired. Then rebuild and install the repo binary.
- After applying, existing version-1 receipts are rewritten by the next capture that verifies the generation; until the new binary is installed the TypeScript check runs.
- Checked in a scratch mirror (macOS): crate tests, the retained-lease crate, 128 of 129 snapshot bun tests (the one left out, `go-workspace-root.test.ts`, runs `repo tools exec`), and the walker and stamps crates compile for Linux (gnu, musl) and Windows. Nothing was run on Linux or Windows.
- Open: `verify` on Windows is refused by design (TypeScript route). `withVerifiedCheckoutSnapshotV1`, `withProjectedCheckoutSnapshotV1`, the release's `fileObserver` check and `verifyFrozenRepoReleaseSourceV1` still read every byte in TypeScript. Callers and who gains: `ports/stamp-verify/callers.md`.
- `ports/selection-cost/selection-cost.rejected.patch.txt` is rejected; do not apply.
- Measured, 191297 rows at load 11–19: stamps 2.7–8.2 s, full content 11–13 s, TypeScript 65–91 s; stamping at capture 3.4–3.8 s. Measured through the whole route, 20012 files at load about 29: capture 9.8 s, native check 0.32 s, TypeScript check 15 s.
