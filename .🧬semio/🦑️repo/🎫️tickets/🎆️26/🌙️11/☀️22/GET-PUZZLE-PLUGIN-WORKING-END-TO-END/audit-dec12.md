# 🔎 Audit Dec 12: Puzzle 2D failures, leftover instrumentation, open items

Read-only audit. No ticket or goal tools, no build or test runs, no git writes, nothing deleted. Logs are in `🗑️generated/`. The check of the logs covers every `*.log` with mtime after `nat-2d.log` (2026-12-11 03:00:29), including the newest one (`sc12-1.log`, 2026-12-12 15:51).

## 1. Latest result of the 24 FAILED tests in nat-2d.log

`nat-2d.log` has **24** unique `... FAILED` test lines, not 23. All 24 were re-run after Dec 11 03:00. None is "never re-run". Result = newest log containing an `... ok` or `... FAILED` line for that test.

| # | Test (leaf name) | Latest result | Log (mtime) |
|---|---|---|---|
| 1 | board_fill_job_cancel_and_supersession_close_exact_mounted_owner | passed | f2d-2.log (Dec 12 03:56) |
| 2 | fill_run_start_complete_finalize_is_one_undo_entry | passed | f2d-2.log (Dec 12 03:56) |
| 3 | a_hundred_placement_fill_is_one_history_entry_that_undoes_and_redoes | passed | ff2d-4.log (Dec 12 06:30) |
| 4 | paid_play_publication_preserves_original_and_moves_the_exact_arc | passed | f2d-2.log (Dec 12 03:56) |
| 5 | puzzle_canonical_native_all_mutation_fields_preserve_serde_originals_and_granted_heap | passed | ti2d-8.log (Dec 12 11:51) |
| 6 | concrete_kinds_round_trip_through_the_central_applier | passed | f2d-2.log (Dec 12 03:56) |
| 7 | puzzle2d_typed_mutation_fixture_and_refusal_law | passed | f2d-2.log (Dec 12 03:56) |
| 8 | history_edit_puzzle2d_owned_optional_flag_inverse_preserves_first_native_owner_and_three_lane_heap_cancel | passed | ti2d-8.log (Dec 12 11:51) |
| 9 | history_edit_puzzle2d_owned_required_region_flag_inverse_preserves_literal_bool_and_three_lane_heap_cancel | passed | ti2d-8.log (Dec 12 11:51) |
| 10 | history_edit_puzzle2d_owned_root_flag_inverse_preserves_literal_absence_and_three_lane_heap_cancel | passed | ti2d-8.log (Dec 12 11:51) |
| 11 | the_prepared_family_inverse_sums_to_the_negative_diff | passed | ti12-1.log (Dec 12 15:43) |
| 12 | history_edit_puzzle2d_optional_text_diagnostics_borrow_raw_intent_and_compose_under_exact_heap_grants | passed | ti12-1.log (Dec 12 15:43) |
| 13 | history_edit_puzzle2d_optional_text_candidate_preserves_full_paged_snapshot_and_displaced_owner_cancel | **failed** | ti12-1.log (Dec 12 15:43) |
| 14 | history_edit_puzzle2d_borrowed_optional_text_preparation_matches_original_paged_chunks_and_alias_cancel | passed | ti12-1.log (Dec 12 15:43) |
| 15 | history_edit_puzzle2d_borrowed_root_flag_preserves_literal_prior_state_and_first_native_owner | passed | ti12-1.log (Dec 12 15:43) |
| 16 | history_edit_puzzle2d_borrowed_required_region_flags_preserve_literal_first_owner_and_zeroheap_cancel | passed | ti12-1.log (Dec 12 15:43) |
| 17 | history_edit_puzzle2d_borrowed_optional_flag_preparation_preserves_exact_native_first_target_and_alias_cancel | passed | ti12-1.log (Dec 12 15:43) |
| 18 | history_edit_puzzle2d_native_optional_flag_candidate_preserves_full_native_owners_and_three_lane_cancel | passed | ti12-1.log (Dec 12 15:43) |
| 19 | history_edit_puzzle2d_native_required_region_flag_candidate_preserves_full_owner_and_three_lane_cancel | passed | ti12-1.log (Dec 12 15:43) |
| 20 | history_edit_puzzle2d_owned_connect_edge_assembly_preserves_native_fields_exact_words_and_granted_cancellation | passed | ti12-1.log (Dec 12 15:43) |
| 21 | history_edit_puzzle2d_native_root_flag_candidate_preserves_full_original_snapshot_and_three_lane_cancel | passed | ti12-1.log (Dec 12 15:43) |
| 22 | registered_owned_json_accepts_the_actual_play_store_authority | passed | sc12-1.log (Dec 12 15:51) |
| 23 | registered_owned_json_converts_cancels_and_keeps_the_same_store_live | **failed** | sc12-1.log (Dec 12 15:51) |
| 24 | original_node_emission_publishes_and_undoes_with_exact_receipts | **failed** | f2d-att4.log (Dec 12 03:57) |

Summary: 21 passed, 3 failed (#13, #23, #24). Test 13 passed in ti2d-5 to ti2d-8 and then failed again in ti12-1, so its last state is failed. Test 24 has no later run than f2d-att4.

## 2. Leftover temporary instrumentation (changed since Dec 8)

Method: `git diff HEAD` (read-only) over `🧰️framework`, `✏️s/🔌️plugins/🧩️puzzle` and `🌎️hub`, then the added `+` lines were matched against `eprintln!`, `println!`, `eprint!`, `dbg!`, `Backtrace::force_capture` and the markers. The full patch and the hit list were temporary files and have been deleted. Test-only prints are marked as such.

### 2a. Puzzle plugin: temporary, all new since HEAD (most clearly temporary)

- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs`: 2D owned-tests probes. `S2DTURN` text in an assert message (line 56), `eprintln!("S2DSTEP …")` (65), `eprintln!("S2DCLOSE …")` (91), `eprintln!("S2DACC …")` (94), and `runner.stage = "S2D retire read" / "S2D close" / "S2D close_job" / "S2D retire output"` (173–174). HEAD has none of these. `fix2d-store-close-dec11.md` says they MUST be removed.
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📤️import-export-and-menus/🦀️.rs:280`: `eprintln!("import5d bytes=…")` (test timing, new).
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️budgets/📥️snapshot-exchange-laws/🦀️.rs:315`: `eprintln!("import3d turns=…")` (test timing, new).
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️context/🏗️raw-app-fixture/🦀️.rs:501`: `eprintln!("DBGTURN …")` for turns over 6000 µs (new). The fix3d-import-worst-turn-dec11 report says its instrumentation was removed, but this line is still in the tree.

### 2b. Framework: new eprintln/println/debug code, not HEAD

Debug or probe code (should be removed or confirmed):
- `🧰️framework/🔨️modules/🎒️pack/🌱️intrinsic/🎮️retained/🧪️tests/🦀️.rs`: three `eprintln!("MEASURE …")` (test).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🦀️.rs`: `eprintln!("E2E {id} sha256 …")` (test).
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️cargo-pass/🦀️.rs`: `eprintln!("[pass] …")`, gated by env `SEMIO_PASS_TRACE`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🦀️.rs`: three `[load-trace]` eprintlns, gated by env `SEMIO_LOAD_TRACE`.
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs:47`: `eprintln!("[TRACE] receiving exit=…")` inside `fn trace()`. I did not check whether callers gate it. The silent-gate lines in `⏱️context/🦀️.rs` are gated by `runtime_diagnostics_enabled()`.
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs` and `📋️rows/🦀️.rs`: `Backtrace::force_capture` behind env `SEMIO_DEBUG_INVALID`.
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🗜️tree-value-controls/🦀️.rs`: `println!("tree-value-controls case …")` (test).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧪️tests/🪶️slice-memory/🔭️owners/🟨️.mjs`: "Probe" script with `PROBE_DIR`/`PROBE_OWNERS` and `console.log("SUMMARY …")`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧪️tests/🟦️.ts`: env `PROBE` pointing at `probe.json` (test).

Probably product code, not temporary (verify): the many `eprintln!`/`println!` in repo CLI verbs (`🚀️release`, `🧹️code-style`, `🎮️command`, `🔁️reinstall`, `🧩️os`, `🏗️provision-verbs`, `🏃️script-runtime/native_graph.rs`, `🧬️twin-projection`, and others). They print localized `Text`, so they are user output. Also `PROBE_MILLISECONDS` in `🏃️process/🧰️tools/🏃️run/🟦️.ts` and `GIT_PROBE_MILLISECONDS` in the git module, which are timeouts.

Already at HEAD (not new): `[TRACE] world3d …` in `app-runtime` and `frame-transaction`, and `runtime_diagnostics_enabled` in `job/context`.

### 2c. Markers printed in recent logs: source lookup

- `[INSTR] unit=… trace=… us=… step=…`: last seen in `hl3d-b7.log` (Dec 12 10:09). No source in the three trees (`git grep` on tracked files finds nothing). Not determined where it was printed. It has disappeared since 10:09 (not seen in hl3d-b8 11:58 or later), so it was most likely removed after that time. Source line not found.
- `[FINPROBE] hundred-placement fill run completes/finalizes`: last seen in `ff2d-4.log` (Dec 12 06:30). Source removed. The fix2d-fill-finalize report says FINPROBE was removed. Absent from the current source.
- `S2DSTEP demand=…`: still printed in `sc12-1.log` (Dec 12 15:51). Source: 2D owned-tests file line 65 (2a above). Still present.
- `S2DBT`, `S2D_ARM`: last seen in `i5d-12.log` (Dec 11 21:37) and `i5d-10.log` / `f2d-2.log`. No source now. The `S2D_ARM` hit in f2d-2 is a compile error (`cannot find value S2D_ARM`). Removed.
- `i5dstage`, `i5dturn`: last seen in `i5d-7.log` (Dec 11 08:42). No source now. The fix5d-import-budget report says to remove them, and the later note says they were removed.
- `S2DACC`, `S2DCLOSE`: only in the source (2a). Not seen in logs.

## 3. Items marked open, unverified, not run, or "remove later" (dec10 and dec11 reports)

Keyword scan of `*-dec11.md` and `*-dec10.md`. This is a keyword scan (open, unverified, not run, not verified, not yet, pending, remove, left, still). It is not a full read of every report.

- `fix2d-store-close-dec11.md`: neither verification run has run (queued, positions 2 and 4). `sc2d-dec11-fix.log` still hits the same panic. Not statically verified: other PagedText close consumers. Not yet identified: which allocation in the PagedText retirement is unreceipted. REMOVE: S2D probes in the 2D owned-tests file (`S2DTURN`, `S2DPROBE`/`s2d` map, `S2D` stage strings). The `S2DPROBE`/`s2d` map is not in the current file. The other S2D probes are still there.
- `fix2d-fill-finalize-dec11.md`: fix applied, verification pending. `finlaw-6` did not run (crate does not compile). The law test is unverified. REMOVE: FINPROBE block (already removed from source). Pending: ff2d-2 rerun (its result is pending in that report).
- `fix2d-prep-dec11.md`: "Fixed (not yet compiled or run)". Has an "Open, with leads" section.
- `fix2d-editor-dec11.md`: prime suspect unverified, needs one instrumented run. Run e2d-5 queued. Chains e2d-all (e2d-5), e2d-fill (e2d-8) and e2d-fix2 (e2d-9) left queued.
- `fix2d-close-quote-dec11.md`: NOT YET VERIFIED. Verification run q2d-1 (typed-json, 4000 MB) queued more than 85 minutes.
- `fix2d-original-emission-dec11.md`: native runs queued, baseline `o2d-1.log` never ran. REMOVE: `o2d-1.log` at ticket close.
- `fix5d-import-budget-dec11.md`: NOT fixed, NOT verified. The 4096-turn law still missed (5346 turns). Worst turn 38–64 ms is unattributed. Run i5d-10 not verified. Temporary `i5dstage`/`i5dturn` to remove (later note says removed).
- `fix-pack-resumable-dec11.md`: law still fails. Open: post-Load host turns need their own grant or yield bound. Encoder law tests do not compile (unrelated errors). 5D import fails its time budget.
- `fix3d-import-worst-turn-dec11.md`: 26.3/21.6/12.4 ms worst turns not explained by step time. DBGTURN still in tree (see 2a), despite the report saying it was removed.
- `img-lane-growth-dec11.md`: `pjs-run-2.log` outcome not known when written.
- `split2d-schema-dec11.md`: `cargo check` of the split 2D crates queued and never admitted (not run).
- `cap-lingering-run-dec11.md`: which handle keeps the loop alive after the command ended could not be observed.
- `cap-lingering-run-dec10.md`: the exact post-exit step that blocked the Dec 10 wrappers could not be observed after the fact.
- `converge-g1-m04-dec11.md`: replica daemon not running (supervisor restarted about 03:09). The 21 older conflicts were left for their owners.
- `rcp-receipt-regression-dec10.md`: root cause NOT isolated, fix not made, guest not rebuilt. Regression test `a_window_binds_the_family_receipt_only_when_no_direct_posting_shares_it` added but not run.
- `rcp-static-analysis-dec10.md`: proposed native reactor-level law (drive one editor-style typed command through the window helpers) is described but not written or run.
- `fix3d-import-dec10.md`: rerun NOT VERIFIED by execution (queued in `fix3d-defects.log`). Budget-test rerun "a_large_import_streams" pending.
- `nat-native-tests-dec10.md`: 2D run "not completed" (compile error in connect-handles-preparation at that time). Plugin root "not run". Coordinator audit items 2 to 5 not done. `//#region` markers left in 3D files.
- `ts-puzzle-dec10.md`: `publication-authority-audit` "not run" (needs a parent process envelope). Budget-refusal open item for the puzzle TS test inputs.
- `dec8-halflanded-exports-dec10.md`: `puzzle-js:test` still fails (exit 1 in the nx run). Duplicate fixtures left untouched.

Not determined: whether the Dec 10 and Dec 11 items above were later closed in reports that were not in this scan (for example in the `fix2d-*-dec11` files with later notes). Each item is listed as the report states it.
