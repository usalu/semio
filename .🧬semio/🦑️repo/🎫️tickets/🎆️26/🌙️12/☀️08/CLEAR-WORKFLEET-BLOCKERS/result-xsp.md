# Lane XSP: split semio-s-artifact-stdio-xlsx-base-model (12/12)

## Measured (limitsMeasureCrateV1, all entry kinds incl. lib-test/test)
- model before: 23 files, 240671 B, **4032 active lines** at entry `lib (test)`; lib/bin/build only = exactly 4000. So with test cfg it was already over the 4000 limit.
- largest files: schema/diff 1619, inferences/workbook 435, snapshot 278, construction 236, io text-diff 211, sqlite subset 195.
- After-split numbers: NOT re-measured yet (see Not done).

## Done (written, edits compile-atomic by construction but NOT yet compiled)
- New member crate `semio-s-artifact-stdio-xlsx-base-snapshot-model` at `.../🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust` (Cargo.toml + `🦀️.rs`, files re-rooted by `#[path]`, none moved). It owns schema `snapshot`, `refusal`, `construction`, `inferences::workbook` and the io `binary/text/sqlite` `snapshot` codecs (they implement foreign traits on `XlsxSnapshot`, so they must live with the type: orphan rule). Estimated ~1880 lines moved; model keeps diff (1619), io diff codecs, artifact root, array-formula (~2150, 54 %).
- Model re-exports at unchanged paths (`schema::{refusal,construction,snapshot}`, `inferences::workbook`, `io::{binary,text,sqlite}::snapshot`) via `pub use` in the model lib and the three `🚪️io/*/🦀️.rs` glue files; dependents untouched.
- Registered: xlsx `Cargo.toml` member + `workspace.dependencies`, model Cargo.toml dependency, `📋️build-owners.json` entry (JSON valid).
- Stale, not edited: fixture lists `🪐️space/.../🔀️xlsx-dependency/🔣️.json` and `🧩️composition/🔣️.json` that name the old crate list.

## Sweep (bn2 extended to lib-test/test/example/bench; `🗑️generated/xsp-sweep.ts`, out `🗑️generated/xsp/sweep-out.txt`, table `sweep-table.md`)
- 5379 manifests: 159 at >=95 % of a limit with test entries: 64 over, 95 near (collapsed 23 catalog-entities crates, which are 1-file data crates at ~99 % bytes).
- Worst over: ifc4x3-mvd 1.665, puzzle-2d-text-inverse 1.438, fem-2d-editor-session 1.339, layout-editor 1.256, value-snapshot-read 1.244, value-retained-clone 1.22, puzzle-2d-mutations 1.19, pdf-testkit 1.14, reactor-lifecycle 1.14, ui-retained-tree-tree 1.14, repo-cargo-unit-hashes 1.14, replica-engine 1.13 (more in sweep-table.md).
- xlsx-base-inferences measures 4001 lines (1 over, with tests); xlsx-base-vocabulary 3991, retained-store 0.995, worksheet-foundation 0.992 are next in the xlsx family.
- Caveat: whether repo cargo admission counts test entries is unconfirmed; lib-only the figures are lower.

## Verified-by
- Nothing compiled. Two `repo cargo check -p semio-s-artifact-stdio-xlsx-base-snapshot-model` runs: first killed by coordinator after 1h40 idle (lock deadlock); second queued on capacity ledger then compiled deps, then sat at 0 % CPU (cargo 85622 under repo wrapper 48199) with no rustc child for ~46 min. Reported rather than waiting further, per coordinator.

## Not done
- compile check of the new crate and model, fixing any path/dependency errors (likely: unused deps in new Cargo.toml to prune; possible `pack` alias or derive path issues)
- re-measure both crates, tests of model + dependents, Cargo.lock refresh via `repo cargo -- metadata`

## Update (checks 2-4, 12/12 ~06:00)
- check2: failed at manifest load because a concurrent writer clobbered my xlsx `Cargo.toml` + `📋️build-owners.json` entries; re-applied in place (both now contain the snapshot-model entries).
- check3: failed in generated-source producer actor-typegen (peer reverted `cargoSelectionPeakHintV1` in cargo-grant; coordinator restored it).
- check4: failed in generated-source producer schema-entity-catalog: `Export named 'repositoryCacheLaneReservationsV1' not found` in `.../🏪️store/🎟️reservation/🟦️.ts` (peer tooling half-edit; installed repo/contract mismatch, reinstall running). Log `🗑️generated/xsp/check4.txt`. My crates were never reached, so compile status of the split is still UNKNOWN.
- xlsx-base-inferences split: not done, it is TS2's (cluster C3 in brief-test-splits.md / result-bn3.md).
- Still to do once repo cargo works: check both crates, `metadata` lock refresh for locks listing xlsx-base-model, re-measure, dependents' tests, then add `semio-s-artifact-stdio-xlsx-base-snapshot-model` to `🪐️space/.../🔀️xlsx-dependency/🔣️.json` retainedXlsxByLock (hub lock after opc-diff; fixture-sweep lock after base-model). `🧩️composition/🔣️.json` needs no change (symbolPackages names the model, which still exports the paths).

## Update 2 (check5, 07:50)
- Tooling now works; check5 compiled the framework closure and stopped at the first xlsx error, NOT in my crates: `semio-s-artifact-stdio-xlsx-base-replacement-equality` (`🧬️mutations/↩️retained-inverse/replacement-equality.rs:61`): `no method named item_demand found for RetainedEqualityOwner<T>`. Same in git HEAD: HEAD's `🌱️value/🌳️tree/🟰️equal/🦀️.rs` has `demand`/`work_demand`/`close_demand` but never `item_demand`, so this crate (and every xlsx crate depending on it, i.e. the model closure) did not compile before my split either. Its only caller is `post-equality-drive.rs:63` (`1 + child` items). Not fixed here: the replacement for an item-count quote is an API decision for the owner of retained-inverse / the equal module.
- Also 4 transient `failed to write .../fingerprint/invoked.timestamp` errors (peer cargo churn on the shared target; disk has 109 GiB free).
- Split compile status: still unverified. Lock refresh / re-measure / dependents tests / xlsx-dependency fixture remain pending behind this.
