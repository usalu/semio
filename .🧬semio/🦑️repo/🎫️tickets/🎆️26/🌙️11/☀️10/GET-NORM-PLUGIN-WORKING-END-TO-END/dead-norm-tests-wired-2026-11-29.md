# Dead norm tests wired (2026-11-29)

Input: `unmounted-norm-tests-2026-11-29.md` (112 files). Result: 60 are false positives, 41 deleted (coverage consolidated), 3 deleted as superseded, 8 mounted.

Compile status: NOT compile-verified. The coordinator's `publication-priority.hold` forbids new `repo capacity run` requests, so my queued runs were stopped before the gate admitted them. All edits are static. Rerun once the hold file is gone: `wire-norm-tests-compile.sh <family> -p <crate>...` (families and crates below). Nothing was tested.

## 1. Not dead: scenario-family adapters (60 files, untouched)

Each `🧪️tests/<scenario>/🦀️.rs` sits beside a `🥒️.feature` and a `🐍️.py`. It is the Rust SUBJECT adapter of the language-agnostic scenario host (`semio_repo_test_host::Adapter`, same convention as the pets and course products). The `🔮️oracles/🔣️.json` manifests reference these files. No cargo crate compiles them by design. Mounting would break them (they need `semio_repo_test_host` and the `🔮️oracles/🥒️steps` layer), and deleting would remove live coverage. The audit script cannot see this path.

- `⚖️en1990` (6): ↩️round-trip-en1990-1, ⚖️mutate-en1990-1, 🎯️oracle-comparison-en1990-1, 📇️catalogue-en1990-1, 🚄️rail-and-overrides-en1990-1, 🚦️check-outcome-en1990-1
- `⚡️din18599` (1): ⚡️mutate-din18599-1
- `🌍️en1997` (6): ↩️round-trip-en1997-1, 🌍️geotechnics-en1997-1, 🌍️mutate-en1997-1, 🎯️oracle-comparison-en1997-1, 📇️catalogue-en1997-1, 🚦️check-outcome-en1997-1
- `🌬️din16798` (1): 🌬️mutate-din16798-1
- `🏋️en1991` (5): ↩️round-trip-en1991-1, 🎯️oracle-comparison-en1991-1, 🏋️en1991-catalogue, 🏋️mutate-en1991-1, 🚦️check-outcome-en1991-1
- `🏛️en1992` (5): ↩️round-trip-en1992-1, 🎯️oracle-comparison-en1992-1, 🏛️mutate-en1992-1, 📇️en1992-catalogue, 🚦️check-outcome-en1992-1
- `🏭️vdi3805` (1): 🏭️mutate-vdi3805-1
- `📇️iso16757` (1): 📇️mutate-iso16757-1
- `🔩️en1993` (10): ↩️round-trip-en1993-1, 🌐️storey, 🎯️oracle-comparison-en1993-1, 🏷️section-class, 🔩️mutate-en1993-1, 🔭️special-parts, 🕸️frame-eigen, 🚦️check-outcome-en1993-1, 🧮️clauses, 🧾️vid-checks
- `🧩️en1994` (5): ↩️round-trip-en1994-1, 🎯️oracle-comparison-en1994-1, 🚦️check-outcome-en1994-1, 🧩️mutate-en1994-1, 🧮️catalogue-en1994
- `🧱️din4108` (1): 🧱️mutate-din4108-1
- `🪨️en1996` (5): ↩️round-trip-en1996-1, 🎯️oracle-comparison-en1996-1, 📇️en1996-catalogue, 🚦️check-outcome-en1996-1, 🪨️mutate-en1996-1
- `🪵️en1995` (5): ↩️round-trip-en1995-1, 🎯️oracle-comparison-en1995-1, 📇️catalogue-en1995-1, 🚦️check-outcome-en1995-1, 🪵️mutate-en1995-1
- `🪶️en1999` (4): ↩️round-trip-en1999-1, 🎯️oracle-comparison-en1999-1, 🚦️check-outcome-en1999-1, 🪶️mutate-en1999-1
- `🫨️en1998` (4): ↩️round-trip-en1998-1, 🎯️oracle-comparison-en1998-1, 🚦️check-outcome-en1998-1, 🫨️mutate-en1998-1

## 2. Deleted

- 41 din16798 `🧬️mutations/<leaf>/🧪️tests/✅apply/🦀️.rs` files (every leaf folder, plus the then-empty `🧪️tests` folders). They were a copy-pasted template (`crate::mutations::<leaf>` paths, `Din16798Snapshot::default()`). All 41 kinds are already exercised by the mounted `🧬️mutations/🧪️tests/🔬️unit` (`all_sample_mutations`, 52 kinds, mutate and inverse restores). The only unique check, `assert_mutation_inverse_sum_law`, moved into that mounted file as `every_mutation_kind_inverse_diffs_sum_to_the_negative_diff`.
- `🫨️en1998/…/🚪️io/📝️text/🔺️diff/🧪️tests/🔬️unit/🦀️.rs`: one `change-site-s-ap-r` diff test. Superseded by the mounted `mutation_vectors` law table, which has a committed `✏️change-site-s-ap-r` vector. The crate it used (`mut_buildings_site`) was not even a dependency of that crate.
- `🧩️en1994/…/🚪️io/📝️text/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`: duplicate of the mounted `🔬️op-round-trip` test.
- `🏋️en1991/…/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`: stale API (`crate::document::AnnexChoice`) and per-kind round trips already covered by the mounted `mutation_vectors` (round trip plus inverse-sum law for every kind) and `kinds-catalog`.

## 3. Mounted (8)

| File | Mounted from | Drift fixed |
|---|---|---|
| en1997 `💡️inferences/🧾outline/🧪️tests/🔬️unit` | `🧾outline/🦀️.rs` (`#[cfg(test)] #[path] mod tests;`) | none |
| en1998 `💡️inferences/🧾outline/🧪️tests/🔬️unit` | `🧾outline/🦀️.rs` | none |
| en1999 `💡️inferences/🧾outline/🧪️tests/🔬️unit` | `🧾outline/🦀️.rs` | rewritten: old `crate::standards::v1::…` path and nonexistent `member_count`, `section_count`, `annex` fields replaced by the sibling family's field-count and determinism tests |
| din16798 `💡️inferences/🧪️tests/🔬️unit` | `💡️inferences/🦀️.rs` | none |
| en1997 `🧬️mutations/🧪️tests/🔬️kinds-catalog` | `🧬️mutations/🦀️.rs` | none |
| en1997 `🧬️mutations/🧪️tests/🔬️unit` | `🧬️mutations/🦀️.rs` | `crate::document::AnnexChoice` became `semio_s_plugin_norm_compliance::AnnexChoice`; `compliant_demo` imported from the model crate; `vcs::apply_mutation` became `apply_en1997_mutation`; inverse steps replayed in reverse; unused `Mutation` import dropped |
| en1991 `💡️inferences/🧪️tests/🔬️completion` | en1991 root `🦀️.rs` (like `inferences_compliance_report`) | none found statically |
| vdi3805 `✏️editor/🧪️tests/🧩️nested` | `✏️editor/🦀️.rs` | `crate::protocol::apply_mutation` became `apply_vdi3805_mutation` |

## 4. Compile and test results

None run (see top). Crates to verify: en1997 `-mutations -inferences`; en1991 `semio-s-artifact-norm-en1991`; din16798 `-inferences -mutations`; en1998 `-inferences`; en1999 `-inferences`; vdi3805 `-editor`. Risk points: the en1991 completion test (string and enum fields), `DslValue::float` and `ChangeProductConfiguration` in the vdi3805 nested test, and the en1997 unit test's 100+ leaf constructors.
