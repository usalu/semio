# FEM wasm core size: attribution and fixes (2026-12-10)

Input: `C:\t\wf\wasm32-wasip2\browser\semio_hub_fem_component.wasm` (opt-level 3 `browser` profile, 383 MB; code section 365 236 121 B in 702 772 functions) and the 726 wasm32 rlibs of `C:\t\wfb\wasm32-wasip2\browser\build\*\out` (1 964 337 functions, 866.8 MB code; the rlibs keep symbols, the final wasm is stripped).

## 1. Method (tools in this folder, inputs kept)

- `wasm_size_attrib.py <final.wasm> <out.json> <rlib dir> [workers]`: parses every rlib's wasm objects (symbol table plus `reloc.CODE`), hashes each function body with its relocation fields zeroed, and does the same for the final wasm with every candidate relocation mask of the same size. Wasm-ld pads relocation fields, so a linked body equals its object body outside those bytes. A body that appears n times in the final wasm marks at most n rlib functions as live. Result: 692 490 of 702 772 final functions (98.5 %) matched, 686 450 rlib functions / 339.6 MB are live; 1 277 887 functions / 527 MB of rlib code are dead at link time (never reach the wasm, so ignore them for size).
- `wasm_size_report.py <out.json> 50 <demangler.exe>`: top-N tables by host crate, defining crate, generic family and cross-crate duplicates. The rlibs use v0 mangling, so generic arguments are in the symbol; `wasm_demangle.rs` (stdin to stdout through `rustc-demangle`, build: `rustc --crate-type rlib rustc-demangle-0.1.28/src/lib.rs`, then `rustc wasm_demangle.rs --extern rustc_demangle=...`) demangles them, and a family is the demangled path with generic arguments stripped (instances = live functions per family).
- `wasm_rlib_compare.py`, `wasm_rlib_families.py`: per-crate rlib code bytes between two build dirs, and top families inside one rlib. `wasm-share-generics-experiment.sh <lane> [rustflags]` builds `semio-plugin-actor-input-wire` and `-decoder` (plus their 300 dependencies) for `browser` in a private lane to measure a change without the 383 MB link. `retirement-native-test.sh` runs native tests.
- Rejected check, point 2 of the ask: no `wasmtime`, `cranelift`, `wasmparser`, `regalloc`, `gimli`, `wasm-encoder` or `wast` symbol exists in any rlib that reaches the component (0 functions). The core is all `semio-*` code.

## 2. Findings

1. 54 % of live code is the same generic instance codegenned in many crates. Groups with identical full demangled path (incl. generic arguments): 112 814 groups, 436 249 extra copies, 242.8 MB live in multi-copy groups, 182.4 MB removable by keeping one copy (158.1 MB non-closure, 24.3 MB closures). Cause: rustc enables `share-generics` only at opt-level 0, 1, s and z; the `browser` profile is opt-level 3, so every downstream crate (the four FEM apps, router, actor-input decoder and wire, the artifact editors, 50 crates in the worst case) re-instantiates the framework's generics.
2. One family dominates: `semio-framework-value-retirement` defines 141.5 MB (41.7 %) of live code, 83.6 MB of it `RetirementFieldsPair<L, R>` (171 k functions; one type per record field chain, every `RetirementCursor` method generic, 12 120 instances of `reply_with` alone at 2.3 KB). `Deferred<T>`/`Optional<T>`/`Collection<T>` close_into add 17 MB.
3. Next layers: `OriginalWorkAuthority::with_loan` closure bodies 18.7 MB (4 449 instances), drop glue 15.0 MB (49 226 instances), `semio-framework-value-native-record-machine` / `native-receiver-protocol` / `native-owned` per-record instances (apply, drive, poll, advance_turn: about 30 MB, 100 to 350 instances each at 5 to 15 KB), `StepContext::with_original_effect_at` 2.8 MB.
4. Host crates: the four app crates hold 24 MB each (96 MB), router 16.5 MB, actor-input decoder and wire 16 MB each, the artifact editors 8 to 13 MB each. `semio_s_artifact_stdio_*` (txt tests, binary editor, binary io registry, dwg) is 21 MB live: a feature-gate candidate if the FEM component does not need those formats (not changed, needs a product decision).

## 3. Changes

| # | change | file | measured | expected on the 383 MB core |
|---|---|---|---|---|
| 1 | Outline `RetirementFieldsPair`: every behaviour (`reply_with`, step, demand, birth, work, active child) is now a non-generic `pair_*` function over `&mut dyn RetirementCursor` children; the generic `RetirementCursor` impl is one-line forwarders (`PairInvoke` replaces the per-closure `step_with<F>`). Identical logic, the trait stays object safe. | `🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs` | In the `wire` crate the Pair/Deferred/Optional families go from 1.07 MB to 0.44 MB (decoder 0.39 MB); the 302 shared rlibs (these two hosts and their dependencies) shrink from 126.7 to 108.4 MB code (-14.4 %), `wire` 17.33 to 16.62 MB, `decoder` 17.28 to 16.71 MB. | Pair family is 83.6 MB live; -59 % is about -49 MB (12.8 % of the core). |
| 2 | `-Z share-generics=yes` for every `wasm32-wasip2` build, so a downstream crate links the upstream instance. Behaviour-neutral. | `.cargo/config.toml` (`[target.wasm32-wasip2] rustflags`) | Same two-host lane, changes 1+2 together: 126.7 to 95.1 MB (-25 %), i.e. -12 % beyond change 1 alone; the retirement families in `wire` fall to 0.07 MB; `manifest-app-surface` 4.81 to 1.60 MB, `kernel` 4.74 to 2.75, `plugin-abi` 2.60 to 1.24, `os-store-replay` 1.63 to 0.43. | Upper bound 158 MB non-closure cross-crate duplicates; a lane with only 2 hosts understates it (the final link has 50 hosts). Expect -40 to -100 MB after change 1. |

Caveat on the numbers: the comparison baseline (`C:\t\wfb`) was built in an earlier session with the same profile and flags, the experiment lanes with `SEMIO_BUILD_MODE=prototype`; no final link was made. The share-generics lane was not linked into a component, so the first coordinator rebuild is also its link test (revert: delete the two flag words in `.cargo/config.toml`).

Native tests (lane `C:\t\bl`, `-j 3`, nightly-2026-07-20): `-p semio-framework-value-retirement` (all 8 test targets, including the `unit` and `inline` suites that drive `RetirementFieldsPair` through `artifact_retire_struct`) and `-p semio-framework-value-factory` pass, no failures.

## 4. Expected result and what is still needed for 100 MB

383 MB - 49 (1) - 40..100 (2) = about 235 to 295 MB core. Remaining levers, in measured order, none done:
1. `opt-level = "s"` for the `browser` profile (prototype's s plus thin LTO gave 245 MB with assertions on): typically -25 to -35 % of what is left.
2. Same outlining for `Deferred<T>`, `Optional<T>`, `Collection<T>` close_into (17 MB; T-specific work is only the cold quote, cold release and `admit_retirement_cursor`, pass them as fn pointers), `OriginalWorkAuthority::with_loan` callers (closure bodies; pass `&mut dyn FnMut`), `NativeReceiverBackingCloseState::drive`/`NativeReceivingChild::poll`/`machine::apply` (about 30 MB; keep the per-type part in a small typed shim and run the state machine on erased receivers).
3. Drop glue 15 MB (49 k instances): flatten big enum payloads behind `Box<dyn ...>` where they are only retired.
4. Decide whether the stdio artifact registry (21 MB) belongs in the FEM component.

## 5. Files

Changed: `🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs`, `.cargo/config.toml`.
Ticket inputs (kept): `wasm_size_attrib.py`, `wasm_size_report.py`, `wasm_demangle.rs`, `wasm_rlib_compare.py`, `wasm_rlib_families.py`, `wasm-share-generics-experiment.sh`, `retirement-native-test.sh`.

## 6. Attribution tables (top 50, live code only, MB = 1e6 B; names shortened: `sf_` = `semio_framework_`, `RET` = `semio_framework_value_retirement`)

rlib functions 1964337, rlib code bytes 866811736, live (matched into final) 686450 fns / 339628680 B; final 702772 fns / 365236121 B; matched final fns 692490

#### By host crate (rlib the instance was codegenned in)

| # | name | live MB | live fns | live % | rlib MB | rlib fns |
|---|---|---|---|---|---|---|
| 1 | `semio_hub_fem_2d_editor_app` | 24.12 | 48048 | 7.1 | 24.94 | 52885 |
| 2 | `semio_hub_fem_2d_viewer_app` | 23.94 | 47623 | 7.0 | 24.83 | 52768 |
| 3 | `semio_hub_fem_3d_viewer_app` | 23.78 | 46859 | 7.0 | 24.79 | 52374 |
| 4 | `semio_hub_fem_3d_editor_app` | 23.72 | 46446 | 7.0 | 25.00 | 53139 |
| 5 | `semio_hub_fem_router` | 16.53 | 30582 | 4.9 | 17.81 | 36675 |
| 6 | `semio_plugin_actor_input_decoder` | 16.11 | 29512 | 4.7 | 17.28 | 34678 |
| 7 | `semio_plugin_actor_input_wire` | 15.93 | 28770 | 4.7 | 17.33 | 35027 |
| 8 | `semio_s_artifact_fem_2d_editor` | 12.76 | 19050 | 3.8 | 15.27 | 31039 |
| 9 | `semio_s_artifact_fem_3d_editor` | 11.27 | 14054 | 3.3 | 15.38 | 31485 |
| 10 | `semio_s_artifact_stdio_binary_editor` | 9.14 | 11543 | 2.7 | 25.87 | 54397 |
| 11 | `semio_s_artifact_fem_2d_model` | 6.21 | 10535 | 1.8 | 8.62 | 18983 |
| 12 | `semio_s_artifact_stdio_binary_io_registry` | 6.03 | 5596 | 1.8 | 30.79 | 61556 |
| 13 | `semio_plugin_runtime_ops` | 5.73 | 11931 | 1.7 | 8.21 | 18742 |
| 14 | `semio_s_artifact_fem_2d_results_state` | 5.30 | 9172 | 1.6 | 7.55 | 18277 |
| 15 | `semio_s_artifact_fem_2d_editor_model_window` | 5.13 | 9740 | 1.5 | 6.38 | 15579 |
| 16 | `semio_s_artifact_fem_3d_model` | 4.85 | 5487 | 1.4 | 8.65 | 19078 |
| 17 | `semio_s_artifact_fem_3d_editor_results_window` | 4.62 | 7735 | 1.4 | 7.47 | 17902 |
| 18 | `semio_s_artifact_fem_3d_editor_model_window` | 4.60 | 7891 | 1.4 | 6.43 | 15780 |
| 19 | `semio_os_store_space` | 4.56 | 12003 | 1.3 | 6.86 | 16084 |
| 20 | `semio_s_artifact_stdio_txt_tests` | 4.19 | 2912 | 1.2 | 33.54 | 63991 |
| 21 | `semio_framework_manifest_app_surface` | 3.36 | 9371 | 1.0 | 4.81 | 12634 |
| 22 | `semio_os_history_schema` | 2.92 | 7240 | 0.9 | 3.20 | 8359 |
| 23 | `semio_framework_kernel` | 2.72 | 8318 | 0.8 | 4.74 | 12738 |
| 24 | `semio_plugin_job_receiving` | 2.67 | 6530 | 0.8 | 5.26 | 10800 |
| 25 | `semio_plugin_reactor_extension_ingress` | 2.54 | 6571 | 0.7 | 2.85 | 8292 |
| 26 | `semio_plugin_decl_views` | 2.40 | 6760 | 0.7 | 3.22 | 9483 |
| 27 | `semio_plugin_decl_emission` | 2.00 | 4676 | 0.6 | 2.26 | 5966 |
| 28 | `semio_s_artifact_fem_2d_io` | 1.95 | 3447 | 0.6 | 3.04 | 7588 |
| 29 | `semio_s_artifact_fem_2d_viewer` | 1.87 | 3469 | 0.5 | 2.46 | 6764 |
| 30 | `semio_os_io` | 1.83 | 4152 | 0.5 | 2.10 | 5288 |
| 31 | `semio_plugin_job` | 1.79 | 4413 | 0.5 | 2.27 | 5805 |
| 32 | `semio_plugin_abi` | 1.70 | 5047 | 0.5 | 2.60 | 7407 |
| 33 | `semio_plugin_window_kits` | 1.64 | 5787 | 0.5 | 5.55 | 15012 |
| 34 | `semio_os_channel` | 1.59 | 4170 | 0.5 | 1.91 | 5205 |
| 35 | `semio_s_artifact_fem_2d_diff` | 1.59 | 3252 | 0.5 | 5.68 | 11431 |
| 36 | `semio_os_store_replay` | 1.55 | 3827 | 0.5 | 1.63 | 4465 |
| 37 | `semio_s_artifact_fem_2d_mutations` | 1.53 | 2721 | 0.5 | 2.51 | 6278 |
| 38 | `semio_os_store_space_history` | 1.45 | 4634 | 0.4 | 2.45 | 6818 |
| 39 | `semio_plugin_extension` | 1.44 | 3528 | 0.4 | 1.89 | 4952 |
| 40 | `semio_framework_manifest_view_model` | 1.43 | 2793 | 0.4 | 1.69 | 3417 |
| 41 | `semio_plugin_document_media` | 1.42 | 3619 | 0.4 | 1.71 | 4843 |
| 42 | `semio_framework_tool_run` | 1.41 | 4034 | 0.4 | 2.40 | 6269 |
| 43 | `semio_s_artifact_fem_3d_viewer` | 1.30 | 1756 | 0.4 | 2.49 | 6844 |
| 44 | `semio_plugin_reactor_receiving_completed` | 1.30 | 3521 | 0.4 | 1.94 | 5601 |
| 45 | `semio_framework_tool_run_presentation` | 1.29 | 3644 | 0.4 | 1.44 | 4364 |
| 46 | `semio_s_artifact_fem_3d_diff` | 1.25 | 1995 | 0.4 | 5.71 | 11276 |
| 47 | `semio_plugin_reactor_jobs` | 1.24 | 3220 | 0.4 | 1.67 | 4707 |
| 48 | `semio_s_artifact_fem_3d_mutations` | 1.21 | 1493 | 0.4 | 2.58 | 6304 |
| 49 | `semio_s_artifact_fem_3d_io` | 1.18 | 1877 | 0.3 | 3.11 | 7713 |
| 50 | `semio_plugin_plugin_program` | 1.13 | 2141 | 0.3 | 1.70 | 3521 |

#### By defining crate (first path segment / trait crate)

| # | name | live MB | live fns | live % | rlib MB | rlib fns |
|---|---|---|---|---|---|---|
| 1 | `sf_value_retirement` | 141.53 | 385431 | 41.7 | 371.38 | 1117430 |
| 2 | `sf_value_control_contract` | 24.99 | 9449 | 7.4 | 32.01 | 16452 |
| 3 | `core` | 24.46 | 90196 | 7.2 | 63.88 | 259701 |
| 4 | `sf_job_context_step` | 12.52 | 12838 | 3.7 | 16.25 | 18652 |
| 5 | `sf_value_native_record_machine` | 9.83 | 12224 | 2.9 | 11.82 | 16559 |
| 6 | `sf_value_native_receiver_protocol` | 9.76 | 8319 | 2.9 | 11.05 | 12284 |
| 7 | `sf_value_retirement_contract` | 8.83 | 62054 | 2.6 | 21.03 | 144855 |
| 8 | `sf_value_clone_source` | 6.90 | 7211 | 2.0 | 16.09 | 18264 |
| 9 | `sf_value_native_decoding` | 5.20 | 2597 | 1.5 | 20.40 | 14005 |
| 10 | `sf_value_native_owned` | 4.61 | 3617 | 1.4 | 5.13 | 4800 |
| 11 | `sf_value_paged_list` | 4.40 | 4754 | 1.3 | 9.74 | 11110 |
| 12 | `sf_job` | 4.27 | 1774 | 1.3 | 6.06 | 2564 |
| 13 | `sf_value_native_receiving_frame` | 4.14 | 9129 | 1.2 | 5.24 | 10503 |
| 14 | `sf_value_factory` | 3.48 | 3846 | 1.0 | 6.64 | 9205 |
| 15 | `sf_io_control` | 3.33 | 1099 | 1.0 | 10.88 | 3341 |
| 16 | `std` | 3.14 | 6583 | 0.9 | 8.39 | 17228 |
| 17 | `sf_value_retained_clone` | 3.11 | 4300 | 0.9 | 42.22 | 61537 |
| 18 | `sf_replication_history_index` | 2.55 | 1556 | 0.8 | 6.90 | 4174 |
| 19 | `alloc` | 2.17 | 4375 | 0.6 | 8.59 | 27065 |
| 20 | `sf_replication_history` | 2.08 | 834 | 0.6 | 7.12 | 2695 |
| 21 | `sf_value_native_encoding` | 1.88 | 856 | 0.6 | 17.95 | 8664 |
| 22 | `sf_dsl_record_model` | 1.74 | 2622 | 0.5 | 6.11 | 14345 |
| 23 | `sf_value_native_storage` | 1.66 | 2300 | 0.5 | 4.91 | 6322 |
| 24 | `semio_plugin_ownership` | 1.45 | 1527 | 0.4 | 2.57 | 2574 |
| 25 | `sf_value_allocation_return` | 1.42 | 1745 | 0.4 | 2.32 | 5193 |
| 26 | `sf_value_intrinsic` | 1.37 | 1264 | 0.4 | 31.65 | 33149 |
| 27 | `semio_plugin_window_config` | 1.35 | 698 | 0.4 | 1.36 | 724 |
| 28 | `sf_job_receiving` | 1.27 | 362 | 0.4 | 1.67 | 535 |
| 29 | `semio_os_history_record_decode` | 1.19 | 799 | 0.3 | 1.59 | 1055 |
| 30 | `semio_os_store_engine_replay` | 1.15 | 805 | 0.3 | 1.90 | 1228 |
| 31 | `semio_os_store_one_item_publication` | 0.95 | 989 | 0.3 | 1.60 | 2008 |
| 32 | `semio_os_store_replay` | 0.93 | 505 | 0.3 | 2.64 | 1786 |
| 33 | `sf_value_original_slot` | 0.87 | 954 | 0.3 | 1.78 | 2250 |
| 34 | `serde_core` | 0.86 | 1425 | 0.3 | 1.44 | 4237 |
| 35 | `semio_os_store_replay_operation` | 0.83 | 651 | 0.2 | 1.20 | 1070 |
| 36 | `sf_value_shared_issuance` | 0.83 | 962 | 0.2 | 1.37 | 1869 |
| 37 | `semio_os_history` | 0.80 | 255 | 0.2 | 2.46 | 484 |
| 38 | `semio_os_vcs` | 0.79 | 1574 | 0.2 | 1.98 | 4161 |
| 39 | `semio_plugin_tool_run_operations` | 0.78 | 743 | 0.2 | 1.08 | 1154 |
| 40 | `sf_value_snapshot_read` | 0.73 | 777 | 0.2 | 1.55 | 1916 |
| 41 | `semio_os_store_initialization_replay` | 0.71 | 427 | 0.2 | 1.05 | 640 |
| 42 | `semio_os_store_ledger` | 0.70 | 398 | 0.2 | 1.44 | 942 |
| 43 | `semio_os_store_engine` | 0.65 | 172 | 0.2 | 2.05 | 415 |
| 44 | `semio_plugin_instance_ladders` | 0.60 | 340 | 0.2 | 1.18 | 672 |
| 45 | `sf_job_return_budget` | 0.57 | 375 | 0.2 | 1.04 | 735 |
| 46 | `semio_os_store_canonical_json` | 0.56 | 463 | 0.2 | 1.21 | 1023 |
| 47 | `sf_io_sqlite_snapshot` | 0.56 | 487 | 0.2 | 4.09 | 3427 |
| 48 | `sf_job_worker_authority` | 0.52 | 377 | 0.2 | 0.82 | 653 |
| 49 | `sf_value_ordered` | 0.50 | 297 | 0.1 | 0.80 | 537 |
| 50 | `sf_pack_record_retained` | 0.48 | 226 | 0.1 | 0.61 | 290 |

#### By generic family (path without hash and generic args)

| # | family | live MB | live instances | avg B | rlib MB |
|---|---|---|---|---|---|
| 1 | `<sf_value_retirement::retirement::RetirementFieldsPair>::reply_with` | 27.56 | 12120 | 2274.0 | 65.49 |
| 2 | `<sf_value_control_contract::work_action::loan::OriginalWorkAuthority>::with_loan` | 18.67 | 4449 | 4197.0 | 21.45 |
| 3 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_step_controlled` | 15.44 | 8922 | 1730.0 | 36.76 |
| 4 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_original_step` | 15.43 | 8922 | 1728.0 | 36.73 |
| 5 | `core::ptr::drop_glue` | 15.01 | 49226 | 304.0 | 33.02 |
| 6 | `<sf_value_retirement::retirement::Deferred as sf_value_retirement::retirement::RetirementCursor>::close_into` | 10.72 | 7173 | 1495.0 | 24.87 |
| 7 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_demand` | 5.22 | 11431 | 456.0 | 13.07 |
| 8 | `<sf_value_retirement::retirement::Optional as sf_value_retirement::retirement::RetirementCursor>::close_into` | 3.98 | 2504 | 1590.0 | 9.27 |
| 9 | `sf_value_retirement::retirement::admit_retirement_cursor` | 3.78 | 4758 | 795.0 | 8.09 |
| 10 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_depth_demand` | 3.39 | 8037 | 421.0 | 8.70 |
| 11 | `sf_job_context_step::component::original_close_context::close_original_effect_step_at` | 3.38 | 1745 | 1935.0 | 3.84 |
| 12 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_work_byte_demand` | 3.27 | 8007 | 408.0 | 8.43 |
| 13 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_selected_work_byte_demand` | 3.25 | 8065 | 403.0 | 8.33 |
| 14 | `<std::thread::local::LocalKey>::with` | 3.05 | 6341 | 480.0 | 7.67 |
| 15 | `<sf_job_context_step::component::StepContext>::with_original_effect_at` | 2.78 | 3562 | 780.0 | 3.31 |
| 16 | `<sf_value_retirement::retirement::collection::Collection as sf_value_retirement::retirement::RetirementCursor>::close_into` | 2.51 | 1541 | 1631.0 | 6.82 |
| 17 | `sf_job::component::original_construction::original_construction_step` | 2.51 | 747 | 3365.0 | 3.54 |
| 18 | `<sf_value_native_receiver_protocol::backing::NativeReceiverBackingCloseState>::drive` | 2.49 | 343 | 7261.0 | 2.74 |
| 19 | `sf_value_retirement::retirement::record::admit_field_with` | 2.10 | 2375 | 882.0 | 8.94 |
| 20 | `<sf_value_native_receiving_frame::BoundProducerDrive as sf_value_native_receiving_frame::OriginalProducerDrive>::invoke` | 2.09 | 3421 | 612.0 | 2.25 |
| 21 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_original_birth_step` | 2.04 | 8775 | 232.0 | 5.34 |
| 22 | `sf_value_control_contract::authoring::invoke_original` | 1.97 | 651 | 3025.0 | 2.28 |
| 23 | `<sf_value_native_receiver_protocol::NativeReceivingChild>::poll` | 1.96 | 1695 | 1153.0 | 2.13 |
| 24 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_close_byte_demand` | 1.79 | 6940 | 257.0 | 5.33 |
| 25 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_birth_bytes` | 1.79 | 6938 | 257.0 | 5.33 |
| 26 | `sf_io_control::component::snapshot::run_frame` | 1.72 | 113 | 15209.0 | 5.75 |
| 27 | `sf_value_native_record_machine::machine::apply` | 1.70 | 227 | 7507.0 | 1.80 |
| 28 | `<sf_value_retirement::retirement::Deferred as sf_value_retirement::retirement::RetirementCursor>::next_demand` | 1.66 | 6759 | 246.0 | 4.03 |
| 29 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_computational_work` | 1.63 | 9566 | 170.0 | 4.23 |
| 30 | `<sf_value_native_owned::owned::tree::NativeReceiveSlot>::advance_turn::{closure#3}` | 1.53 | 336 | 4568.0 | 1.67 |
| 31 | `<sf_value_retirement::retirement::PagedListRetirement as sf_value_retirement::retirement::RetirementCursor>::close_into` | 1.51 | 423 | 3569.0 | 3.64 |
| 32 | `<sf_job_context_step::component::StepContext>::with_original_effect_at::{closure#1}::{closure#0}::{closure#1}` | 1.48 | 2758 | 536.0 | 2.00 |
| 33 | `<sf_value_native_encoding::native_encoding::NativeEncodeControl>::scoped_depth` | 1.40 | 504 | 2779.0 | 13.95 |
| 34 | `<sf_value_native_record_machine::machine::NativeRecordReceiver as sf_value_native_receiver_protocol::NativeReceiver>::advance_local` | 1.21 | 227 | 5335.0 | 1.28 |
| 35 | `sf_value_native_record_machine::machine::field_apply` | 1.17 | 364 | 3226.0 | 1.26 |
| 36 | `<sf_job_context_step::component::StepContext>::with_native_receiving_exact_interruption::{closure#0}` | 1.16 | 1142 | 1017.0 | 1.41 |
| 37 | `sf_job::component::original_construction::original_construction_step::{closure#1}::{closure#0}::{closure#0}` | 1.14 | 746 | 1528.0 | 1.61 |
| 38 | `<sf_job_context_step::component::StepContext>::with_retained_loan` | 1.05 | 387 | 2717.0 | 1.26 |
| 39 | `<sf_value_native_receiver_protocol::slot::NativeSlotProducer as sf_value_control_contract::producer::OriginalEffectProducer>::receive` | 1.05 | 328 | 3201.0 | 1.13 |
| 40 | `<sf_value_retirement::retirement::original_result::OriginalResult>::close_reply` | 1.01 | 207 | 4863.0 | 2.97 |
| 41 | `<sf_value_native_decoding::native_decoding::NativeDecodeControl>::with_work_recipient_matching` | 1.00 | 354 | 2824.0 | 1.34 |
| 42 | `<sf_value_native_decoding::native_decoding::NativeDecodeControl>::scoped_depth` | 0.97 | 302 | 3213.0 | 10.35 |
| 43 | `<sf_value_paged_list::list::PagedList>::release_empty_page` | 0.96 | 481 | 1997.0 | 2.12 |
| 44 | `sf_value_native_record_machine::machine::close_poll` | 0.94 | 227 | 4125.0 | 1.00 |
| 45 | `sf_value_retirement::retirement::retirement_input_step` | 0.93 | 1094 | 853.0 | 2.78 |
| 46 | `<sf_value_control_contract::producer::OriginalEffectAuthority>::drive` | 0.93 | 506 | 1840.0 | 1.12 |
| 47 | `<sf_value_factory::owned::FactoryOwnedRetirement>::native_close_into` | 0.88 | 105 | 8367.0 | 1.60 |
| 48 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::requires_original_birth` | 0.86 | 8789 | 97.0 | 2.24 |
| 49 | `<sf_value_native_owned::owned::tree::NativeReceiveSlot>::close_borrowed` | 0.81 | 336 | 2411.0 | 0.89 |
| 50 | `<sf_value_paged_list::list::PagedList>::reserve_page_using` | 0.77 | 222 | 3479.0 | 1.73 |

#### Families by instance count

| # | family | live instances | live MB |
|---|---|---|---|
| 1 | `core::ptr::drop_glue` | 49226 | 15.01 |
| 2 | `<sf_value_retirement::retirement::RetirementFieldsPair>::reply_with` | 12120 | 27.56 |
| 3 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_demand` | 11431 | 5.22 |
| 4 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::recover_close_into` | 10980 | 0.24 |
| 5 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::recover_close_original_into` | 10980 | 0.24 |
| 6 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_into` | 10980 | 0.24 |
| 7 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_original_into` | 10980 | 0.24 |
| 8 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_computational_work` | 9566 | 1.63 |
| 9 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_step_controlled` | 8922 | 15.44 |
| 10 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_original_step` | 8922 | 15.43 |
| 11 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::requires_original_birth` | 8789 | 0.86 |
| 12 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::close_original_birth_step` | 8775 | 2.04 |
| 13 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_selected_work_byte_demand` | 8065 | 3.25 |
| 14 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_depth_demand` | 8037 | 3.39 |
| 15 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_work_byte_demand` | 8007 | 3.27 |
| 16 | `<sf_value_retirement::retirement::Deferred as sf_value_retirement::retirement::RetirementCursor>::close_into` | 7173 | 10.72 |
| 17 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_close_byte_demand` | 6940 | 1.79 |
| 18 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::next_birth_bytes` | 6938 | 1.79 |
| 19 | `<sf_value_retirement::retirement::Deferred as sf_value_retirement::retirement::RetirementCursor>::next_demand` | 6759 | 1.66 |
| 20 | `<sf_value_retirement::retirement::Deferred as sf_value_retirement::retirement::RetirementCursor>::close_original_into` | 6634 | 0.12 |
| 21 | `<std::thread::local::LocalKey>::with` | 6341 | 3.05 |
| 22 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::terminal_is_empty` | 6331 | 0.24 |
| 23 | `<sf_value_retirement::retirement::RetirementFieldsPair as sf_value_retirement::retirement::RetirementCursor>::terminal_release_bytes` | 5430 | 0.27 |
| 24 | `sf_value_retirement::retirement::admit_retirement_cursor` | 4758 | 3.78 |
| 25 | `<sf_value_control_contract::work_action::loan::OriginalWorkAuthority>::with_loan` | 4449 | 18.67 |
| 26 | `<core::option::Option as sf_value_retirement::retirement::controlled::OriginalSlot>::admit` | 3575 | 0.05 |
| 27 | `<sf_job_context_step::component::StepContext>::with_original_effect_at` | 3562 | 2.78 |
| 28 | `<core::option::Option as sf_value_retirement::retirement::controlled::OriginalSlot>::present` | 3479 | 0.04 |
| 29 | `<sf_value_retirement::retirement::controlled::ControlledRetirement as core::ops::drop::Drop>::drop` | 3453 | 0.75 |
| 30 | `<sf_value_native_receiving_frame::BoundProducerDrive as sf_value_native_receiving_frame::OriginalProducerDrive>::invoke_with_proof` | 3421 | 0.58 |
| 31 | `<sf_value_native_receiving_frame::BoundProducerDrive as sf_value_native_receiving_frame::OriginalProducerDrive>::invoke` | 3421 | 2.09 |
| 32 | `<core::option::Option as sf_value_retirement::retirement::controlled::OriginalSlot>::birth_demand` | 3151 | 0.65 |
| 33 | `<sf_value_retirement::retirement::Deferred as sf_value_retirement::retirement::RetirementCursor>::next_computational_work` | 2931 | 0.07 |
| 34 | `<sf_value_retirement::retirement::controlled::ControlledRetirement as core::any::Any>::type_id` | 2921 | 0.11 |
| 35 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::next_birth_bytes` | 2856 | 0.66 |
| 36 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::close_step_controlled` | 2854 | 0.16 |
| 37 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::next_close_byte_demand` | 2829 | 0.65 |
| 38 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::close_original_step` | 2779 | 0.15 |
| 39 | `<sf_job_context_step::component::StepContext>::with_original_effect_at::{closure#1}::{closure#0}::{closure#1}` | 2758 | 1.48 |
| 40 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::close_into` | 2689 | 0.13 |
| 41 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::terminal_release_bytes` | 2667 | 0.20 |
| 42 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::close_original_into` | 2646 | 0.13 |
| 43 | `<core::option::Option as sf_value_retirement::retirement::controlled::OriginalSlot>::cold_drop` | 2628 | 0.47 |
| 44 | `<alloc::vec::Vec as core::ops::drop::Drop>::drop` | 2602 | 0.64 |
| 45 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::recover_close_into` | 2554 | 0.13 |
| 46 | `<sf_value_retirement::retirement::shell::ShellCursor as sf_value_retirement::retirement::RetirementCursor>::recover_close_original_into` | 2524 | 0.14 |
| 47 | `<sf_value_retirement::retirement::Optional as sf_value_retirement::retirement::RetirementCursor>::close_into` | 2504 | 3.98 |
| 48 | `<<sf_job_context_step::component::StepContext>::with_original_effect_at::{closure#1}::{closure#0}::{closure#1} as core::ops::function::FnOnce>::call_once::{shim:vtable#0}` | 2488 | 0.48 |
| 49 | `<sf_value_retirement::retirement::controlled::ControlledRetirement as sf_value_retirement_contract::ErasedSnapshotRetirement>::recover_close_original_into` | 2483 | 0.10 |
| 50 | `<sf_value_retirement::retirement::controlled::ControlledRetirement as sf_value_retirement_contract::ErasedSnapshotRetirement>::close_original_into` | 2483 | 0.10 |

#### Cross-crate duplicate instantiations (identical full demangled path incl. generic args, live)

live bytes in groups with more than one copy: 242.8 MB; removable by sharing one copy per group: 182.4 MB (53.7 % of live code); groups 112814, extra copies 436249

| # | symbol | copies | MB each (max) | removable MB |
|---|---|---|---|---|
| 1 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.016 | 0.71 |
| 2 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.016 | 0.71 |
| 3 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.011 | 0.54 |
| 4 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.011 | 0.54 |
| 5 | `<sf_job_receiving::component::decode_state::OriginalDecodeState>::run_on_caller::<()>` | 27 | 0.015 | 0.36 |
| 6 | `<semio_os_history_schema::HistoryLog>::fold_controlled::{closure#0}` | 5 | 0.093 | 0.35 |
| 7 | `sf_replication_history::retained_fold::fold_history_for_controlled::<alloc::vec::Vec<sf_replication_causal::component::MutationEnvelope>>::{closure#0}` | 5 | 0.091 | 0.32 |
| 8 | `core::ptr::drop_glue::<sf_dsl_record_ownership::FieldValue>` | 293 | 0.001 | 0.31 |
| 9 | `core::ptr::drop_glue::<sf_value_native_outcome::receiving::OriginalReceivingPrimary>` | 344 | 0.001 | 0.27 |
| 10 | `sf_replication_history::retained_fold::decode_history_transition_controlled::<sf_value_paged::paged::PagedBytes<2147483647>>::{closure#0}` | 8 | 0.032 | 0.19 |
| 11 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.004 | 0.19 |
| 12 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.004 | 0.19 |
| 13 | `<sf_value_retirement::retirement::original_result::OriginalResult<core::result::Result<(), sf_value_native_outcome::receiving::OriginalReceivingPrimary>, sf_value_call::NativeCallFailure<core::result:` | 28 | 0.007 | 0.18 |
| 14 | `<sf_value_retirement::retirement::original_result::OriginalResult<core::result::Result<(), sf_value_native_outcome::receiving::OriginalReceivingPrimary>, sf_value_call::NativeCallFailure<core::result:` | 28 | 0.007 | 0.18 |
| 15 | `core::ptr::drop_glue::<semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::component::Fem2dMutation>` | 47 | 0.004 | 0.17 |
| 16 | `core::ptr::drop_glue::<semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::component::Fem3dMutation>` | 47 | 0.004 | 0.16 |
| 17 | `core::ptr::drop_glue::<sf_value_intrinsic::value::DslValue>` | 667 | 0.000 | 0.16 |
| 18 | `<sf_value_retirement::retirement::original_result::OriginalResult<(), sf_value_call::NativeCallFailure<(), sf_value_control_physical::ValueError>>>::close_reply` | 34 | 0.005 | 0.16 |
| 19 | `<sf_value_retirement::retirement::Deferred<(core::option::Option<sf_value_control_physical::ValueError>, core::option::Option<sf_value_control_physical::ValueError>, core::option::Option<sf_value_cont` | 50 | 0.003 | 0.15 |
| 20 | `sf_replication_history::retained_fold::fold_revert::{closure#0}` | 6 | 0.033 | 0.15 |
| 21 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 12 | 0.013 | 0.14 |
| 22 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 12 | 0.013 | 0.14 |
| 23 | `sf_replication_history::retained_fold::fold_finish::{closure#0}` | 6 | 0.030 | 0.14 |
| 24 | `<sf_value_retirement::retirement::original_result::OriginalResult<core::result::Result<(), sf_value_native_outcome::receiving::OriginalReceivingPrimary>, sf_value_call::NativeCallFailure<core::result:` | 28 | 0.005 | 0.13 |
| 25 | `<sf_job_context_step::component::StepContext>::original_receiving_outcome_exact::<()>` | 20 | 0.007 | 0.13 |
| 26 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<alloc::string::String>, sf_value_retirement::retirement::Deferred<alloc::string::String>>>::reply_with` | 64 | 0.002 | 0.13 |
| 27 | `<sf_value_native_receiving_frame::NativeReceivingEffect>::drive_original_producer_dyn::<sf_value_native_decoding::native_decoding::NativeDecodeControl>` | 25 | 0.005 | 0.13 |
| 28 | `<sf_value_retirement::retirement::original_result::OriginalResult<(), sf_value_native_outcome::receiving::OriginalReceivingPrimary>>::close_reply` | 28 | 0.005 | 0.13 |
| 29 | `core::ptr::drop_glue::<sf_value_retirement_contract::original_failure::OriginalRetirementFailure>` | 688 | 0.000 | 0.12 |
| 30 | `<sf_value_retirement::retirement::PagedListRetirement<u8, 2147483647> as sf_value_retirement::retirement::RetirementCursor>::close_into` | 41 | 0.004 | 0.12 |
| 31 | `core::ptr::drop_glue::<sf_kernel::Effect>` | 36 | 0.005 | 0.12 |
| 32 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.002 | 0.12 |
| 33 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.002 | 0.12 |
| 34 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_retirement_contract::original_failure::OriginalRetirementFailure>>, sf_va` | 50 | 0.002 | 0.12 |
| 35 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::allocation::NativeAllocationRefusal>>, sf_value_retirem` | 50 | 0.002 | 0.12 |
| 36 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.002 | 0.12 |
| 37 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.002 | 0.12 |
| 38 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.002 | 0.12 |
| 39 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::allocation::NativeAllocationRefusal>>, sf_value_retirem` | 50 | 0.002 | 0.12 |
| 40 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::allocation::NativeAllocationRefusal>>, sf_value_retirem` | 50 | 0.002 | 0.12 |
| 41 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::allocation::NativeAllocationRefusal>>, sf_value_retirem` | 50 | 0.002 | 0.12 |
| 42 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 50 | 0.002 | 0.11 |
| 43 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 19 | 0.006 | 0.11 |
| 44 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::ValueError>>, sf_value_retirement::retirement::Retireme` | 19 | 0.006 | 0.11 |
| 45 | `core::ptr::drop_glue::<sf_value_retirement::retirement::shell::ShellCursor<sf_kernel::__EffectOwnedRetirementSeed>>` | 13 | 0.010 | 0.11 |
| 46 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::allocation::NativeAllocationRefusal>>, sf_value_retirem` | 50 | 0.002 | 0.11 |
| 47 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::allocation::NativeAllocationRefusal>>, sf_value_retirem` | 50 | 0.002 | 0.11 |
| 48 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<(core::option::Option<sf_value_control_physical::ValueError>, core::option::Option<sf_value_control_phy` | 50 | 0.002 | 0.11 |
| 49 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_native_outcome::allocation::NativeDecodeAllocationOutcome>>, sf_value_ret` | 50 | 0.002 | 0.11 |
| 50 | `<sf_value_retirement::retirement::RetirementFieldsPair<sf_value_retirement::retirement::Deferred<core::option::Option<sf_value_control_physical::allocation::NativeAllocationRefusal>>, sf_value_retirem` | 50 | 0.002 | 0.11 |

#### Removable duplicate MB by defining crate

| # | crate | removable MB |
|---|---|---|
| 1 | `sf_value_retirement` | 105.16 |
| 2 | `core` | 15.61 |
| 3 | `sf_value_control_contract` | 6.76 |
| 4 | `sf_value_retirement_contract` | 4.57 |
| 5 | `sf_value_native_record_machine` | 4.46 |
| 6 | `sf_value_native_receiver_protocol` | 4.20 |
| 7 | `sf_value_paged_list` | 3.05 |
| 8 | `sf_value_clone_source` | 2.80 |
| 9 | `sf_job_context_step` | 2.74 |
| 10 | `sf_value_native_receiving_frame` | 2.07 |
| 11 | `sf_replication_history_index` | 2.06 |
| 12 | `sf_value_native_owned` | 2.05 |
| 13 | `sf_value_factory` | 2.01 |
| 14 | `std` | 2.01 |
| 15 | `sf_value_native_decoding` | 1.77 |
| 16 | `sf_replication_history` | 1.51 |
| 17 | `alloc` | 0.98 |
| 18 | `semio_os_history_record_decode` | 0.86 |
| 19 | `sf_value_allocation_return` | 0.82 |
| 20 | `sf_job` | 0.76 |
| 21 | `sf_value_retained_clone` | 0.67 |
| 22 | `sf_job_receiving` | 0.63 |
| 23 | `sf_value_native_storage` | 0.62 |
| 24 | `semio_os_history` | 0.53 |
| 25 | `sf_job_return_budget` | 0.51 |
| 26 | `semio_os_vcs` | 0.47 |
| 27 | `sf_value_original_slot` | 0.45 |
| 28 | `sf_value_snapshot_read` | 0.44 |
| 29 | `sf_value_shared_issuance` | 0.40 |
| 30 | `sf_dsl_record_model` | 0.39 |


## 7. Follow-up (coordinator request): Deferred/Optional/Collection, native receiver machinery, drop glue

Same two-host lane as section 3 (`wasm-share-generics-experiment.sh`, `browser`, no extra flags; baseline `C:\t\wfb`; "after 1" = Pair outlining only).

| rlib code, 302 shared crates | baseline | after change 1 | after change 1 + `Deferred`/`Optional` outlining |
|---|---|---|---|
| total | 126.7 MB, 299 126 fns | 108.4 MB, 316 669 fns | 110.4 MB, 339 777 fns |
| `semio-plugin-actor-input-wire` | 17.33 MB | 16.62 MB | 16.65 MB |
| `semio-plugin-actor-input-decoder` | 17.28 MB | 16.71 MB | 16.72 MB |
| Pair/Deferred/Optional families in `wire` | 1.07 MB | 0.44 MB | 0.42 MB |

1. `Deferred<T>`/`Optional<T>`: I wrote the thin-forwarder form (object-safe `DeferredSlot`/`OptionalSlot` on `Option<T>`/`Option<Option<T>>`, non-generic `deferred_close_step`/`optional_close_step` and demand cores, native tests green) and measured it: no gain (+2.0 MB, +23 k functions), because these cursors are small after inlining, and the dyn slot methods plus coercions cost as much as the removed control flow. Reverted; the tree keeps only change 1. `Collection` was not attempted: its demand and step logic is element-type specific (cold scans over `T`), there is no type-independent core to extract.
2. Per-family truth after dedupe. Counting one copy per identical full symbol (what `share-generics` leaves, with the old Pair): 157.2 MB of the 339.6 MB live code is unique instances (250 k symbols). Top unique families: `OriginalWorkAuthority::with_loan` 14.2 MB (3 378 instances), Pair family about 22 MB (now outlined, change 1), drop glue 3.7 MB, `close_original_effect_step_at` 2.6, `Deferred::close_into` 2.5, `StepContext::with_original_effect_at` 2.1 + 1.2, `original_construction_step` 2.1 + 0.9, `snapshot::run_frame` 1.7, `invoke_original` 1.5, `NativeReceiverBackingCloseState::drive` 1.4, `BoundProducerDrive::invoke` 1.3, `NativeEncodeControl::scoped_depth` 1.1, `NativeReceivingChild::poll` 1.1.
3. Native receiver machinery (`drive`, `poll`, `machine::apply`, `advance_turn`, `advance_local`, `field_apply`, `receive`, `close_poll`): about 8 MB unique after dedupe, not the 30 MB of the cross-crate-duplicated view. Outlining `drive`/`quote` needs an object-safe port over `NativeOwnedStorage<C>` and `C: NativeReceiver<I,T>` with a dozen methods; the measured result of the same pattern on Deferred/Optional says the forwarders eat the gain on mid-size bodies, so I did not do it blind. Expected at most 2 to 3 MB.
4. Drop glue: 49 k instances / 15.0 MB in the baseline, but 11.5 k unique types / 3.7 MB after dedupe (largest single glue 21 KB, the four `VcsArtifactApp` apps). Glue is generated per type by rustc; the only source lever is fewer or smaller types, which `share-generics` already delivers (about 11 MB). Nothing to outline.
5. What still moves the needle, in order: `OriginalWorkAuthority::with_loan` (14.2 MB) is not the loan wrapper, its size is the closure bodies of the generic callers it inlines (`OriginalDecodeState::run_on_caller`, `original_construction_step`, `with_original_effect_at`: per producer-type combinations nested three to five loans deep); the fix is to erase the producer type at the outermost call (take `&mut dyn OriginalWorkPort`-style recipients in those callers) so the nested closures stop being per-combination, a design change in `semio-framework-value-control-contract`/`job-context-step` that I did not start; the `browser-small` profile (opt-level s, thin LTO) the coordinator is building; the 21 MB stdio artifact registry decision.

Native tests after the final tree (`-p semio-framework-value-retirement`, lane `C:\t\bl`, -j 3): all 8 test targets pass, 0 failed. `-p semio-framework-value-factory` passed on the same Pair change (section 3); the intermediate Deferred/Optional variant also passed both before it was reverted.
