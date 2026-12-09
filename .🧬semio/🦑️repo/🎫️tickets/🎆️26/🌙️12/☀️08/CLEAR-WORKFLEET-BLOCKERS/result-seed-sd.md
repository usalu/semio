# Lane SD: NativeSeedTemplate id migration

Meaning of `id`: a stable literal chosen once per plan (per variant for plans with variants). `NativeSeedTemplate::same` compares identity, kind, part count and the next quote; function addresses never take part. No registry existed; a uniqueness test was added.

## Call sites (all under `🧰️framework/🔨️modules/🌱️value/` unless noted)

| Site | id |
| --- | --- |
| `🧬️retained-clone/🗺️ordered-map/🔁️clone-cursor` | `retained-clone.ordered-map.cursor` |
| `🧬️retained-clone/⚙️engine/🔤️string` | `retained-clone.string` |
| `🧬️retained-clone/⚙️engine/🔢️scalar` (macro) | `native_seed_template(id)` now takes the id; the impl macro passes `concat!("retained-clone.scalar.",stringify!($type))` |
| `🧬️retained-clone/⚙️engine/🧱️tuple` (macro) | `concat!("retained-clone.tuple.",stringify!($cursor))` |
| `📸️snapshot/👁️read/🪜️staging` (BoxedOriginalSourceStaging) | `snapshot-read.staging.boxed-original-source` |
| `📸️snapshot/👁️read/🪜️staging` (ResidentOriginalSource) | `snapshot-read.staging.resident-original-source` |
| `📽️projection/🧬️clone` | `projection.clone.immutable-root-cursor` |
| `📽️projection/🧮️array` | `projection.array` |
| `🛬️decode/🧳️owned/🏗️record-machine` | `decode.record-machine.subset` / `.full` |
| `🛬️decode/🧳️owned/🏗️record-machine/🔀️enum` | `decode.record-machine.enum` |
| `🛬️decode/🧳️owned/🌳️value` (option receiver) | `decode.value.option-receiver` |
| `🛬️decode/🧳️owned/🌳️value` (sequence receiver) | `decode.value.sequence-receiver` |
| `🛬️decode/🧳️owned/🔗️sealed-shared-receiver` | `decode.sealed-shared-receiver.subset` / `.full` |
| `🛬️decode/🧳️owned/🧩️record/🌳️source/🗝️key-frame.rs` | `decode.record.schema-key-frame` |
| `🛍️products/💻️os/.../evaluation-source/.../authoring/📦️storage` | `evaluation-source.authoring.storage` |
| tool-machine follow, xlsx (9 sites under `✏️s/`) | already migrated by the peer |

Tests migrated: `🧪️tests/native.rs` (`test.projection-clone.native-seed`), `original-loan.rs` (`test.arc-custody.owner`), seed `template.rs` (`test.template.header`, `test.template.header-other`, `test.template.interior-header`, `test.template.interior-header-other`).

Generic plans (ordered-map, array, staging, ...) use one literal per site, following the peer's tool-machine convention; type parameters are told apart by part count and quote.

## Test semantics changed (seed `template.rs`)

- The foreign field plan (`other`) now has a different id and is refused in every profile (previously debug-only).
- The twin plan (same id, parts, quotes, different write fn) now continues the seed in every profile; the test was renamed `an_equivalent_native_plan_continues_the_seed_in_every_profile`.
- New test `every_native_seed_plan_identity_is_unique` scans `🧰️framework` for constructor literals (ignores `test.` ids) and asserts no duplicates, a lowercase dotted charset and at least 15 plans.

## Verification

`repo cargo` refused (`stale-binary-contract`; reinstall in progress), and the checkout's rustc ingress needs the repo launcher. Fallback used for verification only: system cargo with `--config build.rustc="rustc" --config build.rustc-wrapper=""` and a private target dir in `🗑️generated/sd` (deleted at the end).

- `cargo test` on `semio-framework-value-native-storage`: 20 passed, 0 failed, including the new uniqueness test and migrated template tests.
- Check of the other affected crates: see the final section below.

### Other affected crates (system cargo fallback)

- `cargo check --lib` on native-clone-engine, native-owned, native-record-machine, native-schema-engine, retained-map, snapshot-projection, snapshot-read, retirement, `semio-os-flow-host-read-authoring` and `semio-plugin-tool-machine`: finished, 0 errors, 0 E0061.
- `cargo check --tests` on the same crates: 0 E0061 and no NativeSeedTemplate argument errors. The remaining errors are outside this change: test targets missing `serde` derive/dev-dependencies in the fallback build and peer-owned trait-shape drift (`SnapshotProjection`, `ImmutableRootProjection`, `RetireOwned` test impls missing items). Not touched.
- Repo-native `repo cargo` could not be used (stale-binary-contract while the reinstall runs); rerun it once the install finishes.

## Follow-up: test-target trait-shape drift (not fixed, needs an owner and a decision)

Measured with the system-cargo fallback on `semio-framework-value-snapshot-projection --tests` (97 distinct non-import errors; repo cargo still `stale-binary-contract` while lane IN's install runs). The drift is not a few missing trait items. The test sources target an API that no longer exists:

- `RetireOwned`: tests implement `type Retirement` / `fn retirement`; the trait now requires `RetirementCursor` + `retirement_seed` (`🧳️record/🧪️tests`, `🧪️tests/📦️owned`, `🧪️tests/🦀️.rs`: `Payload`, `InvalidReceiptRoot`, `OwnedRecord`, `RefusingProjectionSource`, `WideRecord`, `NestedRecord`).
- `SnapshotProjection` / `SnapshotProjectionCursor`: tests define `begin_projection`, `advance`, `take`, `begin_close`, `close_step`; the traits now require `advance_into`, `recover_*_into`, `take_into`, `close_started`, `begin_close_*`, `requires_original_*`, `close_original_*`, and are `unsafe`. `ImmutableRootProjection` is now `unsafe` and has no `project_root`. `ProjectionOutput` has no `place`.
- Call-site API removed or reshaped: `RetainedCloneSource::from_owner` / `from_owner_in`, `SealedShared::admit`, `SharedOriginalStorage::admit`, `Record::shared_original_retirement`, `OriginalPostRead::prepare`, `RetainedWorkPoll::unwrap` / `.result`, `NativeMappedReceiver::child_is_closing`, `NativeTryMappedReceiver::validation_refusal` / `retained_input`.
- Several test targets also fail to resolve dev-dependencies (`semio_framework_value_testing_allocator`, `..._testing_admission`, `..._clone_source_testing`, `semio_framework_test_fixtures`, `semio_framework_value_derive`), i.e. the manifest and the tests disagree.

Rewriting these tests means re-deriving each fixture against the redesigned retirement and projection protocol (new cursor and seed semantics), across `snapshot-projection`, `snapshot-read`, `native-owned` (about 20 test targets) and `native-schema-engine`. That is a separate multi-file redesign, not a drift fix. I did not start it, to avoid half-migrated, non-compiling edits in a shared worktree. No non-test (lib) errors exist in the 10 crates.

Not done because `repo cargo` is still blocked: `repo cargo ... test -p` on the 10 crates.

## Follow-up 2: dev-dependency mismatch is a fallback artifact; snapshot-projection test rewrite scoped

Dev-dependency finding (no manifest change needed):
- All five crates exist under their declared names and are correctly listed in the dev-dependencies of `semio-framework-value-snapshot-projection`: `semio-framework-value-testing-allocator` (`🌱️value/🧪️testing/💾️allocator`), `…-testing-admission` (`🌱️value/🧪️testing/📥️admission`), `…-clone-source-testing` (`🌱️value/🧬️retained-clone/🔗️source/🧪️testing`), `semio-framework-test-fixtures` (`🧪️test/🧲️fixture-reader`) and `semio-framework-value-derive` (`🌱️value/✨️derive`). None was renamed or merged.
- The "unresolved import" and "serde_json not found" errors came only from running `cargo check -p <crate> --tests` from the root: these crates are not root workspace members (`cargo metadata --no-deps` lists none of them), and cargo ignores dev-dependencies of non-member path packages. With `--manifest-path <crate>/Cargo.toml` every dev-dep resolves, as the passing native-storage test run showed. Use `--manifest-path` for the fallback (the repo launcher does its own per-artifact resolution). The earlier serde errors in the native-owned list are the same artifact.

Real remaining drift in `snapshot-projection` (`--manifest-path`, 100 errors, test files `🧪️tests/{🦀️,resident,📦️owned}`, `🧬️clone/🧪️tests/native.rs`, `🎟️work/🧪️tests/🦀️.rs`, `🧳️record/🧪️tests/🦀️.rs`, `👁️post/🧪️tests/🦀️.rs`): beyond the unsafe `RetireOwned`/`SnapshotProjection`/`ImmutableRootProjection` shapes, the tests use APIs that are gone or re-signatured: `BankWallet::work_remaining`, `RetainedWorkPoll::unwrap`/`.result`, `ProjectionField::{advance,take_output,begin_close,close_step}`, `begin_projection` on records, `SharedOriginalStorage::admit`, `source_fixture::{capture,close_owned}`, `RetainedCloneStep` import path, and `Box<dyn RetirementCursor>::close_step`. This is a rewrite of the test protocol (original-effect replies, `_into`/`recover_*` cursor steps), not a mechanical edit.

Status: not rewritten. I stopped here instead of landing hundreds of speculative edits in a shared tree where the underlying lib API changed within the same day and the compiler is only reachable through a flaky fallback (cargo processes are SIGTERM'd after a few minutes; run them as managed background commands). `snapshot-read` and `native-schema-engine` test rewrites are likewise untouched. Recommended next step: one agent per crate and per test file, each given the current trait definitions (`🧰️framework/🔨️modules/🌱️value/📽️projection/🦀️.rs`, `♻️retirement/📦️packages/🦀️rust`) plus the crate's error list, starting once `repo cargo` works so the checks use the real launcher.
