# Units that compile a local path into their output

Source: `path-dependent-output` events of `.cache/b/r/m/u/x/offload.jsonl`, 12-21 04:53 to 12-23 02:13: 69 events, 54 crates. No fix now.

The "cause" column is what a source scan of the target (following `#[path]` and `include!`) finds; it is not proven per unit by a byte comparison. A row without a macro needs a look at the output bytes.

| Crate (target) | Events | Output | Cause found | First place |
| --- | --- | --- | --- | --- |
| `allowance` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪂️allowance-backfill/🦀️.rs:24` |
| `background_class` | 1 | test binary | CARGO_MANIFEST_DIR (elsewhere in its package) | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs:74` |
| `backing_model` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🗜️backing-model/🦀️.rs:12` |
| `bounded_json_length` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/📏️bounded-json-length/🦀️.rs` |
| `charge` | 1 | test binary | CARGO_MANIFEST_DIR (elsewhere in its package) | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs:74` |
| `format_rollout` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️format-rollout/🦀️.rs:11` |
| `frontier_depth_law` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🪜️frontier-depth/🦀️.rs` |
| `growth_first` | 1 | test binary | (target not found in the manifests) | `` |
| `head_growth` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs:74` |
| `install_priority` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛠️install-priority/🦀️.rs:48` |
| `integration` | 1 | test binary | CARGO_MANIFEST_DIR | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📚️assets/🦀️.rs:32` |
| `lane_loan` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎟️lane-loan/🦀️.rs:23` |
| `lane_scale` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪟️lane-scale/🦀️.rs:15` |
| `light_lane` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛤️light-lane/🦀️.rs:22` |
| `loan_hold` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔓️loan-hold/🦀️.rs:32` |
| `mutation_vectors` | 1 | test binary | no env! path macro found | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️vectors/🦀️.rs` |
| `never_fits` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚫️never-fits/🦀️.rs:15` |
| `origin_birth_layout` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🔒️birth/🦀️.rs` |
| `original_borrowed_authority` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/🧪️tests/🎟️authority/🦀️.rs` |
| `original_caller_source` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🧪️tests/🦀️.rs` |
| `original_close_context` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🧪️tests/🦀️.rs` |
| `original_decoder_source_close` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/🛬️receiving/♻️close/🧪️tests/🦀️.rs` |
| `original_native_pair_slot` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🏠️native/🧪️tests/🎟️pair-slot/🦀️.rs` |
| `original_native_progress` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/🦀️.rs` |
| `original_native_targeted_retirement` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🏠️native/🧪️tests/🎯️recipient/🦀️.rs` |
| `original_payload_builder` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/🧪️tests/🌍️public/🦀️.rs` |
| `original_receiving_source` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🧪️tests/🦀️.rs` |
| `original_reconcile` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/🔎️reconcile/🧪️tests/🔬️contract/🦀️.rs` |
| `original_semantic_loan` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/📬️outcome/🤝️loan/🧪️tests/🦀️.rs` |
| `original_work_grant` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/🏃️work/🎟️grant/🧪️tests/🦀️.rs` |
| `pending_quote_law` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🪢️pending-quote/🦀️.rs` |
| `persistent_holder` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🗿️persistent-holder/🦀️.rs:22` |
| `producer_original_effects` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🏭️producer/🧪️tests/🦀️.rs` |
| `rebuild_wait` | 1 | test binary | CARGO_MANIFEST_DIR (elsewhere in its package) | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs:74` |
| `scope_quote` | 2 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🧪️tests/🎟️scope-quote/🦀️.rs` |
| `semio_framework_actor_retained_context` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs` |
| `semio_framework_capacity_decision` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪁️backfill-horizon/🦀️.rs:13` |
| `semio_framework_capacity_run_request` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🦀️.rs` |
| `semio_framework_job` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust/🦀️.rs` |
| `semio_framework_job_return_budget` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🦀️.rs` |
| `semio_framework_pack_json` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🎒️pack/🔤️json/🦀️.rs` |
| `semio_framework_pack_json_native_input` | 1 | test binary | no env! path macro found | `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🪪️native-input/🦀️.rs` |
| `semio_framework_repo_cargo_broker` | 7 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🌱️growth/🦀️.rs:293` |
| `semio_s_artifact_norm_en1996_masonry_formulas` | 1 | rmeta | CARGO_MANIFEST_DIR | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️masonry-formulas/🦀️.rs:40` |
| `semio_s_plugin_norm_compliance_core` | 3 | rlib | CARGO_MANIFEST_DIR | `✏️s/🔌️plugins/📕️norm/⚖️compliance/📐️quantities-clauses-and-text/🔢️units/🧪️tests/🔬️unit/🦀️.rs:6` |
| `semio_s_plugin_norm_compliance_tests` | 1 | test binary | no env! path macro found | `✏️s/🔌️plugins/📕️norm/⚖️compliance/🧪️tests/🥣️companion/📦️packages/🦀️rust/🦀️.rs` |
| `service_rebuild` | 1 | test binary | CARGO_MANIFEST_DIR (elsewhere in its package) | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs:74` |
| `starvation` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚦️starvation/🦀️.rs:11` |
| `starvation_snapshot` | 2 | test binary | CARGO_MANIFEST_DIR (elsewhere in its package) | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs:74` |
| `top_mark` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️top-mark/🦀️.rs:60` |
| `unit` | 1 | test binary | no env! path macro found | `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧪️tests/🔬️unit/🧪️.rs` |
| `unreachable_head` | 1 | test binary | CARGO_MANIFEST_DIR | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚧️unreachable-head/🦀️.rs:74` |
| `wait_eta` | 1 | test binary | CARGO_MANIFEST_DIR (elsewhere in its package) | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs:74` |
| `wit_bindgen_rust_macro` | 6 | dylib | (target not found in the manifests) | `` |

Totals: `CARGO_MANIFEST_DIR` in the target itself 19 crates, elsewhere in its package 6, no path macro found 27, no target found 2 (`wit_bindgen_rust_macro` is the external proc-macro dylib, 6 events; `growth_first` is not in a manifest of the live tree). For the 27 the carrier is unknown (a dependency or debug data is possible; not checked).
