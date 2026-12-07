# Renderer host-guest contract identity

Replaces the mtime heuristic of the `--serve-existing` pair check (`native-editor-fault.md` section 2) by an exact comparison of recorded identities. Builds the shared identity on top of the contract module of `browser-authority-refusal.md` (same roots, same path predicate); nothing there is duplicated.

## Law (schema-first)

`🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🧬️schema/🔣️.json`, defs `HostGuestContractIdentityV1` and `HostGuestContractIdentityRecordV1`:

- Files: every regular file below a contract root (`🎭️actor`, `🧵️job`, `🔌️plugin/🖥️host`) whose repository-relative POSIX path matches `contractPathPattern` (`Cargo.toml`, `*.rs`).
- Rows: `[path, sha256(bytes)]`, ordered by NUL-joined UTF-8 bytes, digest = SHA-256 of the compact JSON array (the same row law as `sourceTreeDigest`, `cargoProvenanceRowsDigestV1`).
- Record: `semio-host-guest-contract.json`, exactly `{"schema":"semio.host-guest-contract-identity/v1","digest":"<64 hex>"}` plus one newline; any other encoding is rejected.
- Compatible pair = both records carry the same digest. Nothing else is consulted.

One function computes it: `hostGuestContractIdentityV1(sourceRoot, signal)` (async, cancellable; measured 234 ms on the live tree). Companions: `encode/parse/readHostGuestContractIdentityV1`, `HOST_GUEST_CONTRACT_RECORD_FILE`. `sourceRoot` is `readNativeCallerAuthorityV1(...).sourceRoot`, i.e. exactly the tree the build reads.

## Where it is recorded

| Route | Change |
| --- | --- |
| Renderer, playground native-renderer stage and `repo run ...:native-build` (artifact-rust) | both run `buildNativeRenderer` (`🏗️compiler/🦀️native/📜️script.ts`): identity taken before the build, recomputed after it (build fails if the contract sources changed meanwhile), staged in the same atomic publication as `semio-wgpu-native` through the new cargo build option `stagedRecords` (`🏃️process/📦️artifacts/🏗️native-build/🟦️.ts`; `validate` may now be async) |
| Playground custom native host producer (`nativeHost`) | `buildPlaygroundNativeHost` takes the identity before, re-checks after, writes the record beside the host binary after the store receipt settles |
| Component model | `📦️model/🟦️.ts` writes the record into the model generation next to `🧾️sources.json`; `componentModelGenerationV1` now takes and hashes `contract` (so a model with other contract bytes is another generation); `👓️reading` requires it in the exact roster, parses it strictly and binds it into the generation name |

The component receipt itself (`ComponentReceiptV1`, Rust twin, browser receipts, wire fixtures) is not touched; the record is a sibling file bound by the generation, like the emitter binding.

## Pair check

`🛠️dev/🎮️playground/🚀️serve-existing` (schema, `🟦️.ts`, tests): `judgeNativeServeExistingPairV1({renderer, models[{pluginId, digest}]})`:

- any model digest different from the renderer digest -> `incompatible`, subjects = sorted plugin ids (max 5), refusal `pair-incompatible` (ignores `SEMIO_DEV_STALE_COMPONENT_POLICY=serve`);
- else any absent record (renderer shown as `renderer`) or no models -> `unattested`, refusal `pair-unattested` with subjects;
- else `matched`.

No mtimes, no recorded-vs-live rows, no acceptance of unrecorded artifacts. The collector (`🎮️playground/🟦️.ts`) reads the renderer record beside the published binary (inside the held published-artifact custody) and each retained model's record. `PairRow`/mtime schema parts and `statSync` publication-time probing are removed; `Pair.paths` became `Pair.subjects`.

## Tests (light only, run with `repo tools exec --light bun -- test`)

- `🤝️host-guest-contract/🧪️tests` (6 pass): vectors in `🔣️.json` (`identity.files/edits/expected`), TS function over a materialized temp tree vs pinned digests vs independent Python oracle (`🐍️.py`, hashlib); edits to a contract file or an added contract file change the digest, edits to `README.md` or files outside the roots do not; empty tree refused; record canonical/strict/readable.
- `🚀️serve-existing/🧪️tests` (4 pass): `plan.json` (pair subjects), `pair.json` (9 cases: matched, model/renderer split, sorted+capped subjects, mismatch outranks absence, renderer/model/nothing recorded, no models), schema validation, and a new Python oracle `🐍️.py` of the pair law.
- `📦️model/🧪️tests/🔁️generation-publication` (6 pass, includes new "generation binds its host-guest contract identity" and the updated independent SHA-256 oracle of the generation name).
- `🔌️plugin/📦️reference/🟦️.integration.test.ts` updated to stage the record (heavy, not run). All edited modules transpile (`bun build --no-bundle`).

Not run: cargo builds, `tsc`, the heavy integration tests.

## Consequences

- Existing published renderers and retained models carry no record: the next `--serve-existing` refuses `pair-unattested` (and the model reader refuses a roster without the record) until the next build republishes both. That is intended (no legacy acceptance).
- Model identity is taken at publication from `sourceRoot`; with a managed source cut that is immutable, on a live tree an edit between compile and publication is not detected for models (renderers and hosts do detect it).
- `native-editor-fault-pair-probe.ts` in this ticket uses the removed row/mtime API and is obsolete; `native-editor-fault.md` section 2 describes the superseded heuristic.
- `renderer-contract-identity-probe.ts` prints the live identity (`e9d84af9...` at the time of writing).
