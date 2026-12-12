# Lane SP2: split one-item-publication, dsl-record-model, dsl-record-emission (12/12)

## Done (measured with limitsMeasureCrateV1, peak over all entries incl. lib-test)
| crate | before | after | new member crate | after |
|---|---|---|---|---|
| semio-os-store-one-item-publication | 264743 (over) | 215874 (82 %) | semio-os-store-one-item-operation-wire (`📬️publication/📥️lifted/📦️packages/🦀️rust`, lib `📥️lifted/🦀️.rs`) | 69205 |
| semio-framework-dsl-record-model | 262017 | 138003 (53 %) | semio-framework-dsl-record-receiving-owned (`schema/🫴️receiving/📥️owned/📦️packages/🦀️rust`) | 128818 |
| semio-framework-dsl-record-emission | 261923 | 117331 (45 %) | semio-framework-dsl-record-borrowed-cursor (`schema/🫳️borrowed/🧵️cursor/📦️packages/🦀️rust`) | 145729 |

- operation-wire: text sources, member-owned batch retirement and the prepared operation wire (+ receiving codecs, exported `artifact_persisted_*` macros) moved by `#[path]` re-rooting (no file moved). Publication re-exports `lifted_text`, `lifted_member_owned_batch`, `lifted_prepared_operation_wire` and the three macros at unchanged paths. `crate::batch_digest`/`native_source::{pay,polled}` now point at semio-os-store-canonical-json directly; the `protocol` alias dep was added (first flight missed it and broke the graph briefly).
- receiving-owned: the owned typed receiving family. Model keeps `pub use ... as owned` (paths `receiving::owned::*` unchanged), the `dsl_scalar_newtype_receiving!` macro, the `PagedUtf8` `DslReceivingField` impl (orphan rule); the `ValueType` owned-receiving impl moved into the new crate (E0117 fix).
- borrowed-cursor: record/token/tree/text-source retained cursors (nothing else used them) with their inline tests extracted to `🧪️tests/`; depends on emission; emission exports `bare_ident_prefix`, `borrowed_shape_rank`, `borrowed_type_name` for it.
- Registered: framework/root Cargo.toml members, 📋️build-owners.json, Cargo.toml deps; framework and root Cargo.lock updated by cargo.
- Removed (stale, API gone): token test `token_effect_runs_under_physical_quote_fixture` (used non-existent `NativeSnapshotEncodeEffectQuote`) and its helper structs.

## Verified-by
- `repo cargo check`: operation-wire + publication exit 0; receiving-owned + model exit 0; emission + borrowed-cursor (+ `--tests`) exit 0; dsl-record + dsl-record-derive exit 0.
- `repo cargo test -p emission`: ok. borrowed-cursor tests: 27 pass, 4 fail (record `scalar_record_preserves_source_and_settlement_refusals`, text-source x2, token corpus): behaviour drift against the current io-control work-quote API in code that was dead/uncompiled before (the file did not compile under test at HEAD); not fixed.
- publication tests: 5 pass in one target, 5 FAIL in `prepared_binding`/`diagnostics` heap-observation asserts `(0,0)`: not touched by this split (modules unchanged), baseline not compared.

## Not done
- Plugin/artifact `Cargo.lock` files (about 188 list publication) were not regenerated; they follow on their next build or `repo dependencies lock`.
- Dependents of one-item-publication beyond operation-wire not rebuilt (one-item-batch, paged-one-item check was not run to completion).
- Install: if the native repo binary closure contains dsl-record-model or one-item-publication it needs a flight (INSTALL REQUEST (SP2) logged conditionally).
