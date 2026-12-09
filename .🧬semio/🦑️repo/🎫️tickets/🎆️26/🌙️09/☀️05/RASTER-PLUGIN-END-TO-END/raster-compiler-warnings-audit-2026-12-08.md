# 🔎 Raster Compiler Warnings Audit (2026-12-08)

Read-only audit. No source files were edited, no git commands were run.

## Sources

- Primary: `/Users/ueli/Documents/semio/.cache/f/runs/20261208T104507768Z-38073-v7cg7m/output.log`. It is the largest cargo log that contains warnings, with 12,855 `warning:` lines, which matches the ~12,800 figure.
- Cross-check: `/Users/ueli/Documents/semio/.cache/f/runs/20261208T122351336Z-15764-21ygow/output.log`, 11,756 lines. Same shape: `unused_qualifications` 6,803, `unused_imports` 3,086, `dead_code` 463.
- The scratchpad `logs/*.txt` files (`switch-stall-*`, `pixel-work-*`, `derive-*`) hold no raster-named logs. Only `switch-stall-37.txt` carries warnings (11,756 lines), and it mirrors the cross-check run.
- Parser and extracted data: `🗑️generated/warnings-audit/parse.py`, `primary.json`, `second.json` in this ticket.

Counting: 12,855 `warning:` lines = 12,177 warning blocks + 678 per-crate summary lines. Cargo summaries report 14,555 warnings in total, which includes duplicates. Cargo offers machine-applicable suggestions for 10,620 of those (about 73%).

Path note: many paths contain `/📦️packages/🦀️rust/../../`. Rustc prints them literally; they resolve to the sibling directory of the `🦀️.rs` file.

## Top 20 by lint kind

Mechanical verdict: **auto** = rustc machine-applicable suggestion (`cargo fix`), **review** = mechanical rewrite that needs a semantic check, **design** = needs a human decision.

| # | Lint kind | Count | Top crates (count) | Example 1 | Example 2 | Verdict |
|---|---|---:|---|---|---|---|
| 1 | unused_qualifications | 7,074 | ui-contract-builder 385, value-retained-clone 238, value-receiving 223 | `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/📦️packages/🦀️rust/../../♻️retirement/🦀️.rs:11` | `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🏭️construction/🦀️.rs:38` | auto |
| 2 | unused_imports | 3,732 | dwg-read-records 194, dwg-read-objects 194, plugin-instance-stores 138 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📥️import/🧱️records/📦️packages/🦀️rust/🦀️.rs:5` | `🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../♻️original-close/🦀️.rs:2` | auto (generated code: fix the generator first) |
| 3 | dead_code | 492 | dsl-record-emission 24, plugin-reactor-jobs 21, os-store-space-history 13 | `🧰️framework/🔨️modules/⏱️trace/📦️packages/🦀️rust/../../📊️sample-rings-and-sites/🦀️.rs:41` (method `total`) | `🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🦀️.rs:458` (method `close_step`) | design |
| 4 | unused_variables | 291 | os-store-engine-branch 34, value-retirement 22, os-store-space-member 22 | `🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️allocation-return/📦️packages/🦀️rust/../../🔗️shared/📦️original/🦀️.rs:46` (`body`) | `🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:130` (`body`) | review (prefix `_` hides dead logic; some may be missing logic) |
| 5 | unused_extern_crates | 234 | about 5 per crate across many crates (binary, deflate, semio-drawing, ...) | `🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust/🦀️.rs:2` | `🧰️framework/🔨️modules/🗣️dsl/📦️packages/🦀️rust/🦀️.rs:2` | auto |
| 6 | private_interfaces | 145 | plugin-publication-mounted 17, os-store-member-open 13, os-store-sync-native 8 | `🧰️framework/🔨️modules/🌱️value/🗂️ordered/📦️packages/🦀️rust/../../♻️retirement/🦀️.rs:47` (`RootOwner<V>` more private than `TypedOwner`) | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/📦️packages/🦀️rust/../../🧭️tree/🦀️.rs:508` | design (visibility ripple) |
| 7 | hidden_glob_reexports | 46 | plugin-extension 14, value-shared-utf8 4, value-testing-admission 4 | `🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🦀️.rs:5` | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🖨️printing/📦️packages/🦀️rust/../../🦀️.rs:5` | review (replace with explicit re-exports, which CLAUDE.md asks for) |
| 8 | unused_parens | 24 | value-native-encoding 5, plugin-guest-contract 4, plugin-interpreter-runtime 4 | `🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🛂️allocation/🦀️.rs:96` | `🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🫴️recipient/🔁️continuation/🦀️.rs:20` | auto |
| 9 | unused_mut | 24 | os-store-engine 4, value-native-encoding 2, value-native-receiving-frame 2 | `🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🎟️action/🦀️.rs:17` | `🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🎟️effect/🦀️.rs:27` | auto |
| 10 | (no lint tag, mixed) | 20 | value-testing-admission 6, plugin-decl-views 3, value-native-shared-slots 2 | `🧰️framework/🔨️modules/🌱️value/🌳️tree/🟰️equal/📦️packages/🦀️rust/../../🎚️record/🦀️.rs:71` (fields never read) | `🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/🧳️slots/📦️packages/🦀️rust/../../🏭️producer/🦀️.rs:22` (outlives can be inferred) | mixed, per item |
| 11 | non_local_definitions_or_trait_bounds (async fn in public trait) | 15 | pack-source 6, os-store-backbone 6, os-pack-tools 1 | `🧰️framework/🔨️modules/🎒️pack/🚰️source/📦️packages/🦀️rust/../../🦀️.rs:12` | `🧰️framework/🔨️modules/🎒️pack/🚰️source/📦️packages/🦀️rust/../../🦀️.rs:16` | design (needs `Send` bounds decision) |
| 12 | type_alias_bounds | 14 | plugin-decl-views 5, instance-initialization 2 | `🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️effect/🧳️frame/📦️packages/🦀️rust/../../🦀️.rs:241` | `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../../📋️paged-list/🦀️.rs:38` | design (bounds move to the use sites) |
| 13 | deprecated (`fetch_update` to `try_update`) | 12 | value-source-turn 2, value-control-contract 2, replication-history 2 | `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🎟️source-turn/📦️packages/🦀️rust/../../🦀️.rs:21` | `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🎟️source-turn/📦️packages/🦀️rust/../../🦀️.rs:23` | review (confirm `try_update` has identical semantics on the pinned nightly) |
| 14 | ambiguous_glob_reexports | 9 | plugin 5, value-native-decoding 2, value-native-encoding 1 | `🧰️framework/🔨️modules/🌱️value/🛫️encode/📦️packages/🦀️rust/🦀️.rs:2` | `🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/🦀️.rs:2` | review (explicit re-exports) |
| 15 | unused_assignments | 8 | value-persistent 1, job-testing-caller 1, replication-retained-diagnostic 1 | `🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/📦️packages/🦀️rust/../../../🌳️roots/../🔗️persistent/🎮️splice/🦀️.rs:25` (`count`) | `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:26` (`fuel`) | review (possible logic bug, check each) |
| 16 | async_fn_in_trait | 6 | pack-source 1, os-pack-tools 1, os-store-backbone 1 | `🧰️framework/🔨️modules/🎒️pack/🚰️source/📦️packages/🦀️rust/../../🦀️.rs:10` | `🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/⌨️cli/📦️packages/🦀️rust/../../🦀️.rs:99` | design (same as #11) |
| 17 | unused_doc_comments | 5 | control-contract 1, framework-trace 1, native-record-machine 1 | `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/../../🎟️work-action/🫴️borrow/🦀️.rs:100` | `🧰️framework/🔨️modules/⏱️trace/📦️packages/🦀️rust/../../🧮️memory/🦀️.rs:95` | review (move to a plain comment or the right item) |
| 18 | unreachable_patterns | 5 | pack-record-encode-cursor 1, dsl-record-derive 1, plugin-time-travel 1 | `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/📦️packages/🦀️rust/../../../🎒️document/⏳️cursor/🦀️.rs:283` | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/✨️derive/📦️packages/🦀️rust/../../🧹️lifecycle-codegen/🦀️.rs:101` | review (may hide a real match bug) |
| 19 | private_bounds | 4 | value-ordered 1, value-read 1, plugin-interaction 1 | `🧰️framework/🔨️modules/🌱️value/🗂️ordered/📦️packages/🦀️rust/../../♻️retirement/🦀️.rs:44` | `🧰️framework/🔨️modules/🌱️value/🔗️read/📦️packages/🦀️rust/../../🧬️clone/♻️cursor/🦀️.rs:35` | design |
| 20 | unreachable_code | 4 | os-store-engine-bundle 1, plugin-decl-views 1, s-artifact-stdio-semio-value-model 1 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧳️bundle/📦️packages/🦀️rust/../../🦀️.rs:222` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/📦️packages/🦀️rust/../../🕳️empty-lanes/🦀️.rs:12` | review |

Smaller kinds not in the top 20 (each under 5): `non_snake_case`, `dropping_copy_types`, `unused_must_use`, `non_shorthand_field_patterns`, `unpredictable_function_pointer_comparisons`.

## Top 20 by crate

| # | Crate | Count | Dominant kinds | Example location |
|---|---|---:|---|---|
| 1 | semio-ui-contract-builder | 387 | unused_qualifications 385 | `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/📦️packages/🦀️rust/../../♻️retirement/🦀️.rs:11` |
| 2 | semio-plugin-testing-instance-laws | 273 | unused_qualifications 195, unused_imports 78 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/📦️packages/🦀️rust/../../🦀️.rs:9` |
| 3 | semio-framework-value-retained-clone | 253 | unused_qualifications 238, unused_imports 6 | `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📦️packages/🦀️rust/../../🔗️alias/🦀️.rs:4` |
| 4 | semio-framework-value-receiving | 224 | unused_qualifications 223 | `🧰️framework/🔨️modules/🌱️value/🫴️receiving/📦️packages/🦀️rust/../../🦀️.rs:14` |
| 5 | semio-ui-contract-validation | 211 | unused_qualifications 211 | `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🛡️limits/📦️packages/🦀️rust/../../📏️document-limits-and-text-estimates/🦀️.rs:66` |
| 6 | semio-framework-kernel-json | 211 | unused_qualifications 211 | `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/📦️packages/🦀️rust/../../🎠️kernel/🦀️.rs:12` |
| 7 | semio-s-artifact-stdio-dwg-read-records | 197 | unused_imports 194 (generated `✏️s` tree) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📥️import/🧱️records/📦️packages/🦀️rust/🦀️.rs:5` |
| 8 | semio-s-artifact-stdio-dwg-read-objects | 195 | unused_imports 194 (generated `✏️s` tree) | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📥️import/📦️objects/📦️packages/🦀️rust/🦀️.rs:5` |
| 9 | semio-framework-value-native-decode-handoff | 183 | unused_qualifications 182 | `🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️handoff/📦️packages/🦀️rust/../../🦀️.rs:3` |
| 10 | semio-plugin-instance-jobs | 166 | unused_imports 124, unused_qualifications 40 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📦️packages/🦀️rust/../../📥️staging/⏯️tool-run/🦀️.rs:10` |
| 11 | semio-plugin-instance-stores | 163 | unused_imports 138, unused_qualifications 25 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏪️stores/📦️packages/🦀️rust/../../📥️staging/📮️action-ingress/🦀️.rs:20` |
| 12 | semio-os-pack | 151 | unused_qualifications 142, unused_imports 9 | `🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🦀️.rs:8` |
| 13 | semio-plugin-decl-surface | 150 | unused_qualifications 124, unused_imports 19 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../../📥️natural-file/🦀️.rs:15` |
| 14 | semio-plugin-instance-typed-ops | 147 | unused_imports 75, unused_qualifications 71 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📦️packages/🦀️rust/../../📥️staging/🔌️plugin-app-impl/🦀️.rs:4` |
| 15 | semio-framework-value-clone-source | 138 | unused_qualifications 132, dead_code 3 | `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:2` |
| 16 | semio-plugin-instance-ladders | 138 | unused_imports 122, unused_qualifications 11 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📦️packages/🦀️rust/../../🦀️.rs:9` |
| 17 | semio-framework-job-payload | 120 | unused_qualifications 117 | `🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/📦️packages/🦀️rust/🦀️.rs:3` |
| 18 | semio-plugin-instance-children | 118 | unused_imports 100, unused_qualifications 18 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📦️packages/🦀️rust/../../📥️staging/⏪️time-travel/🦀️.rs:29` |
| 19 | semio-plugin-publication-mounted | 114 | unused_imports 83, private_interfaces 17, dead_code 8 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/📦️packages/🦀️rust/../../🦀️.rs:7` |
| 20 | semio-framework-value-factory | 112 | unused_qualifications 94, unused_variables 12, unused_imports 4 | `🧰️framework/🔨️modules/🌱️value/♻️retirement/🏭️factory/📦️packages/🦀️rust/../../📋️vector/🦀️.rs:2` |

## Top 20 by directory (two levels)

| # | Directory | Count |
|---|---|---:|
| 1 | 🧰️framework/🛍️products/💻️os | 5,695 |
| 2 | 🧰️framework/🔨️modules/🌱️value | 2,120 |
| 3 | ✏️s/🔌️plugins | 1,753 |
| 4 | 🧰️framework/🔨️modules/🖱️ui | 854 |
| 5 | 🧰️framework/🔨️modules/🧵️job | 463 |
| 6 | 🧰️framework/🔨️modules/🎠️kernel | 267 |
| 7 | 🧰️framework/🔨️modules/📡️replication | 200 |
| 8 | 🏅️standards/🔖️1 | 150 |
| 9 | 🧰️framework/🔨️modules/🛂️manifest | 119 |
| 10 | 🧰️framework/🔨️modules/🚪️io | 84 |
| 11 | 🧰️framework/🔨️modules/🎒️pack | 80 |
| 12 | 🧰️framework/🔨️modules/🧬️schema | 72 |
| 13 | 🧰️framework/🔨️modules/🗣️dsl | 64 |
| 14 | 🧰️framework/🔨️modules/🏗️mesh-engine | 45 |
| 15 | 🧰️framework/🔨️modules/🧊️3d | 31 |
| 16 | 🧰️framework/🔨️modules/🔲️pixels | 27 |
| 17 | 🧰️framework/🔨️modules/🎭️actor | 25 |
| 18 | 🧰️framework/🔨️modules/⏳️async | 24 |
| 19 | 🧰️framework/🔨️modules/◻️2d | 24 |
| 20 | 🧰️framework/🔨️modules/⏯️tool-run | 17 |

Top-level split: `🧰️framework` 10,274, `✏️s` 1,753, `🏅️standards` 150.

## Mechanical fix assessment

**Safe to apply mechanically (about 11,000 of 12,177 blocks)**
- `unused_qualifications` (7,074), `unused_imports` (3,732), `unused_extern_crates` (234), `unused_parens` (24), `unused_mut` (24). All carry rustc machine-applicable suggestions. Run `cargo fix` per crate, then `cargo fmt` and a full test run.
- Caveat for `unused_imports`: about 390 hits are in the generated `✏️s/.../dwg-read-*` crates. Fix the generator (schema-first), not the output.
- Caveat for `unused_qualifications`: verify whether the lint is enabled by a workspace lint table. I did not check `Cargo.toml`. If it is enabled by the repo, the fix is a one-line config decision that removes ~7,000 warnings in one step.

**Mechanical with review (about 500)**
- `deprecated` `fetch_update` to `try_update` (12): confirm semantics on `nightly-2026-07-20` (from `rust-toolchain.toml`).
- `hidden_glob_reexports` (46) and `ambiguous_glob_reexports` (9): replace globs with explicit re-exports. This matches the CLAUDE.md rule.
- `unused_variables` (291): rustc suggests a `_` prefix. That hides dead logic, so check each case. Some may be missing wiring.
- `unused_assignments` (8), `unreachable_patterns` (5), `unreachable_code` (4), `unused_doc_comments` (5): possible real bugs. Review each.

**Needs human design (about 700)**
- `dead_code` (492): delete or keep per item. Some may be intended API for planned work.
- `private_interfaces` (145), `private_bounds` (4): visibility changes ripple through public APIs.
- `non_local_definitions_or_trait_bounds` (15) and `async_fn_in_trait` (6): public async traits need an explicit `Send` bound decision.
- `type_alias_bounds` (14): move bounds to the use sites.

## Suggested order

1. Confirm the workspace lint setup for `unused_qualifications`, then apply `cargo fix` for the auto group (kinds 1, 2, 5, 8, 9).
2. Fix the `✏️s` generator so the dwg-read crates stop emitting unused imports.
3. Triage the review group, starting with `unused_assignments`, `unreachable_patterns` and `deprecated`, since these may be bugs.
4. Schedule the design group (`dead_code`, visibility, async-trait bounds) as separate tickets.

Generated data for this audit: `🗑️generated/warnings-audit/primary.json`, `second.json`, `parse.py` in this ticket folder.
