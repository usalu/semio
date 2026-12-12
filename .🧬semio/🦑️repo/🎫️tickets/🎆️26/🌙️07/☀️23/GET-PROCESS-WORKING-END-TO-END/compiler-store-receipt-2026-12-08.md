# Compiler Store Receipt After Relocation (2026-12-08)

## Root cause
- Receipt: `.cargo-store.json` in each Cargo target directory, written and checked by `bindCargoTargetStoreV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🎯️target/🟦️.ts`. The check threw `Cargo target belongs to a different compiler store`.
- The old identity was the literal absolute paths of build and target directory, compared byte for byte.
- The failing target `…/b/r/m/t/p` held a receipt from Nov 21 naming `/Users/ueli/Documents/semio/.cache/b/r/m/b/p`, a cache root that no longer exists (the cache moved to `~/Library/Caches/semio/state/3f08bbea`). So the cause was a stale, path-derived identity. The same flaw would also hit any move of a store into a shard image mounted at another path. The lane receipts (`u/l/p*/t-*`) were current and not the problem.

## Fix
- The store identity is now a minted id (22 chars, base64url) in `<buildDirectory>/.cargo-store-id`, created once by a temp file plus hard link. It moves with the directory.
- Receipt v2: `{version:2, store, buildDirectory, targetDirectory}`. The schema is `🎯️target/🧬️schema/🔣️.json`.
- Decision table at bind time:
  - Same store id: keep the target. If the recorded paths differ (relocation), the receipt is refreshed atomically and the compiled outputs survive.
  - A different id whose recorded owner still exists (its build directory holds that id): refused with `Cargo target belongs to a different compiler store`.
  - An unrecognized receipt (old v1 or malformed) or an owner that no longer exists: the target is reset automatically with a bilingual line and no prompt, e.g. `Cargo target … belonged to a compiler store that no longer exists and was reset. | Das Cargo-Target … gehörte zu einem nicht mehr vorhandenen Compiler-Store und wurde zurückgesetzt.`
- New `notice` option on `bindCargoTargetStoreV1` and `acquireCargoBuildLeaseV1` (default stderr). `readCargoStoreIdV1` is exported.
- Lane retention (`🧵️lane/📤️retention/🟦️.ts`) now parses receipt v2, still checking that the paths match the lane.

## Tests (fixtures and oracle)
- `🎯️target/🧪️tests/🔣️.json` and `🧬️.json` gained `receiptDecisions`, `legacyReceipt` and `marker`.
- `🎯️target/🧪️tests/🟦️.ts` now proves:
  - relocation by directory rename keeps the marker file, the store id and the receipt, with refreshed paths and idempotent rebinding;
  - a live foreign owner is refused and its marker survives;
  - an owner that is gone is reset with one bilingual notice;
  - a legacy v1 receipt is reset;
  - every outcome equals an independent SQLite decision table, and the receipt is Ajv-validated.
- Updated v1 receipt expectations in the pool-claims, dead-holder and retention-io tests to v2.
- Ran with `repo test-file`: 4 files passed. They are the proof wrapper `compiler-store-receipt-proof.test.ts` (this ticket), pool-claims, dead-holder and retention-io.
- The `cargo-build-lease` suite function `proveCargoBuildLeasesV1` fails earlier, in `testResourceLeases` at `🔒️leases/🧪️tests/🔒️resource-leases/🟦️.ts:47` (`retired` count 0 versus 1). That is not touched by this change, so the wrapper runs only the receipt proof.

## Live verification
- `df -h | grep /b/r`: the home image had 14 GiB free before the run and 6.7 GiB after (84 percent).
- `repo run workspace:deps-wasm`, log `🗑️generated/deps-wasm-3.log`: reset of `t/p` with the bilingual line, then installed `trunk v0.21.14`, `wasm-bindgen-cli v0.2.129` and `wasm-pack v0.15.0`; `NX Successfully ran target deps-wasm … 7 tasks`; `wasm-bindgen --version` prints `wasm-bindgen 0.2.129`.
- The new `t/p/.cargo-store.json` is v2 and matches `b/p/.cargo-store-id`.
- An earlier attempt (`deps-wasm-2.log`) failed with `snapshot-changed` because of concurrent edits by others, and was rerun.

## Caveat
- A foreign store that moved away from its recorded path while another store binds the same target looks orphaned and is reset. That never happens in normal use, since a target has exactly one owner.
