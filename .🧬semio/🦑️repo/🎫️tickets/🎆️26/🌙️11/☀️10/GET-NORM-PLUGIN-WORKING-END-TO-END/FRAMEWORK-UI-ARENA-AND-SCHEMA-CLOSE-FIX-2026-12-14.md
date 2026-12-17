# Framework UI arena and schema close faults (2026-12-14)

## 1. "UI arena has no accepting lifetime registration"
`tests_8::renders_reference_tables_with_examples` built and projected a UI tree without holding the process-wide arena. The registry refuses a borrow without a registered Source by design; the host registers it, and render tests hold `FixtureUiArena::admit()` (see viewer-ui-arena-registration-2026-12-09.md). Fix: the test now holds the fixture. The registry check is untouched.

File: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📚️catalogue/🧪️tests/🔬️unit/🦀️.rs`

## 2. "schema close changed Source or Work"
The schema close (`🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema`) requires its effect to carry the resident Source turn. `OriginalWorkFixture::retire_owned` closed receivers not needing original control with `close_original_effect_step`, whose effect has no Source turn, so a mid-receive matcher close was refused. The framework laws `a_lifecycle_close_effect_carries_the_resident_source_turn` and `a_plain_result_effect_turn_carries_the_resident_source_turn` state the same rule. Fix: use `close_original_source_effect_step`.

File: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/👷️work/🦀️.rs`

## Verification: NOT COMPLETE
Three `repo cargo --parallelism=1` runs were started (en1990 `--workspace`, then `-p semio-s-artifact-norm-en1990-editor --lib catalogue`). All ended without running a single test: the capacity gate reported "cargo needs at least 2112 MB free ... only 1543-1817 MB above the floor (11+ GB held by other applications)" and units were refused with admission-tempfail ("NOT RUN (capacity, retry later)"). No rustc diagnostic (error[E...]) was produced, so neither edit has been compiled or judged. A rerun is needed when memory is free; targets: the editor crate catalogue test, the 3 `original_bridge_sls_receiving_closes_after_*` tests in the bridge-fatigue-rows crate, and plugin testing caller / job crates.

## Retry after second RESUME
Seven more `repo cargo` attempts (editor crate catalogue test; one plus a 6-attempt loop, 60 s apart) all ended with exit code 2 and zero tests run: the capacity gate still reports only 1298-1462 MB above the floor against the 2112 MB needed, with about 11.8 GB held by other applications. Still no totals; the edits remain uncompiled.

## Verification 2026-12-14
See CARGO-VERIFY-2026-12-14.md: en1990 full run still not executed (capacity gate), edits uncompiled.
