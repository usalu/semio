# 2D store close: 127995 one-byte steps

Root cause (static): `PagedText::close_retained` (value/📝️text/📦️paged/🦀️.rs) clamped the grant to `maximum_items = 1` and called `PagedList::discard_plain_tail` (non-page mode), which discards `min(maximum_items, ...)` = one byte per step. The registered JSON body (~125 KiB, a PagedText<N> retained under the backbone/store) therefore closed in 127995 steps. The page mode (`discard_plain_tail_page`) already exists and is used by PagedListRetirement for octet pages.

Fix:
- `close_retained` now calls `discard_plain_tail_page(effect)` on the parent effect (no nested one-item reborrow): one work unit retires a whole leaf slice bounded by the copy body and leaf length.
- `next_demand` quotes `plain_tail_discard_demand(usize::MAX, body)` to match.
- Law test `paged_text_close_returns_actual_byte_and_release_work_from_one_finite_bank` (paged/🧪️tests/close-work.rs) now asserts one work unit and one copied item per close turn, with removed bytes bounded by the copy body minus headers.
- Removed the `record_retirement_work` backtrace probe from ♻️retirement/🧬️contract/🦀️.rs; `cold_close_ceiling` left untouched.

Verification runs: see 🗑️generated/sc2d-dec11-law.log and sc2d-dec11-fix.log (status appended below).

## Status (22:58)
Edits are in place and the probe is removed, but neither verification run has executed yet. Both are still queued in the repo scheduler (position 2 and 4 for ~2h40, behind other agents' 5d/3D runs):
- 2D failing test: 🗑️generated/sc2d-dec11-fix.log (launched via 🗑️generated/fix2d-run.sh; the script's first stage, a `-p semio-framework-value --lib` filter, matched 0 tests because the law test lives in crate semio-framework-value-paged-text).
- Law test: 🗑️generated/sc2d-dec11-law2.log (`-p semio-framework-value-paged-text --lib paged_text_close`).
Both launcher processes keep running and will write results to those logs. Check `grep "test result" <log>`.
Not statically verified: whether other consumers of PagedText close (the `next_demand` quote now uses usize::MAX items) still agree with the page-mode copy size; the law test update covers this for the bank-driven path.

## UPDATE: the 2D run finished and the failure is unchanged
`🗑️generated/sc2d-dec11-fix.log` (built with the PagedText change): same panic, `advancing=127995 phase=Backbone active_demand=copy 1 depth 7`, test failed after 4.24 s. The PagedText page-discard change therefore does NOT fix this failure; the PagedText hypothesis above is refuted for this path (the change is unverified by its own law test, `sc2d-dec11-law2.log` still queued; revert or keep at the owner's discretion).

Static findings since:
- `PagedBytes` retires through `PagedListRetirement::from_octets` (octet_pages=true): page-wise, demand copy = items+16, never copy 1.
- `u8` is an `artifact_retire_leaf`, so `retirement_element_copy_bytes()==1` and plain PagedList<u8> also quotes copy items+16.
- `Collection<u8>` (Vec<u8>) quotes `count*1+8`, `Bytes` (String/Vec<u8> cursor) quotes `size_of::<usize>()`, `size_of::<Vec<u8>>()` or `size_of::<bool>()`.
- Demand copy_bytes exactly 1 therefore matches only `size_of::<bool>()` (a flag-flip step such as PagedText `closing`, `Bytes` empty-with-no-capacity, or the PagedListRetirement `terminal_is_empty` quote adds 1 to a PagedList size, not 1 alone) or a one-element step of a 1-byte non-leaf type. Depth 7 means a deep nested cursor chain under `ArtifactStoreBackboneRetirement.member` (RetainedMemberInbound -> RetainedCausalBatchReceiver/MutationEnvelope row) or `member_retirement`, which the backbone steps via `close_factory_ticket` / `admit_typed_controlled_retirement`; this was not traced to a leaf.
Next step needed: the single backtrace probe (print `Backtrace::force_capture()` once at step ~60000 inside `ArtifactStoreBackboneRetirement::close_step` or `record_retirement_work`), one 2D run (~4 s once the cargo lock is free; the queue wait was >3 h).

## UPDATE 2 (Dec 12 03:55)
- Law test run `sc2d-dec11-law2.log` failed (close-work.rs:20:126, work 1 vs 0): page-mode narrows a copy-denied grant to a smaller page and performs work, contradicting the per-byte law. The PagedText page change did not cure the 2D failure either, so BOTH the `PagedText::close_retained`/`next_demand` change and the close-work.rs edit are REVERTED to the original (byte-identical logic). Re-verification of the original law: `🗑️generated/sc2d-dec11-law3.log` (queued).
- Coordinator hypothesis (zero-item funding livelock) re-read against the harness (2D owned tests `close_store`): `last` with `maximum_items: 0` is just the end of each turn's item stock (the loop runs GRANT.maximum_items=64 inner steps, then the next turn re-funds); `advancing` counts steps with non-zero progress, so 127995 real progress steps, not idle iterations. The nested `maximum_items: 1` grant in `close_inner` is re-created per `close_inner` call from the turn's grant, so it is re-funded every step.
- `🗑️generated/sc2d-dec11-probe.log` (tree as of 01:07, other agents' edits included) no longer reaches the 127995-step close: it fails earlier at 2D owned-tests line 56 `actual operation backing equals its original receipt`, left (96928, 85448) right (14768, 32696) (heap requested/released vs receipt). So the failure frontier has moved with concurrent framework edits; this is a different (allocation-receipt) failure, origin not yet identified.
- Next run `🗑️generated/sc2d-dec11-probe2.log` (queued, position 5 at 03:52, build ~52 min) has two LOCAL PROBES in the 2D owned-tests file ✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs: (1) `S2DTURN` extra fields in the line-56 assert message (origin, cleanup, stage, specimen, spent, grant, heap), (2) `s2d` BTreeMap + `S2DPROBE` eprintln in `close_store`. REMOVE BOTH after reading probe2 (grep S2D in that file).

## UPDATE 3 (probe results, 07:50)

- probe4/probe5 (S2DTURN) located the line-56 mismatch exactly: turn cleanup=true, stage "S2D retire output" (i.e. `runner.retire(output)` in `exported`, retiring the exported PagedText after close_job), specimen=1, grant 64 items / 1 MiB copy, spent = {copied_items 64, copied_bytes 20557, retained_capacity 14768, released 32696}, heap = requested 96928 / released 85448. So one 64-step retirement turn of the owned PagedText output allocates about 82160 B and frees about 52752 B that its receipt never reports (net 29408 B retained unreceipted). The 127995-step close was not reached in these runs (failure is earlier).
- Not yet identified: which allocation inside the PagedText retirement step is unreceipted. probe6 adds an `S2DSTEP` per-step heap-vs-progress print inside `Runner::retire` (the 2D owned tests file, closure of `close_original_retained_step`); run `sc2d-dec11-probe6.log` is queued (attempt 1 was killed by the host watchdog, exit 143; attempt 2 queued at position 2).
- Diagnostics still in the 2D owned tests file and MUST be removed afterwards: the `s2d` BTreeMap + `S2DPROBE` eprintln in `close_store`, the `S2DTURN` text in the line-56 assert message, the `runner.stage="S2D ..."` assignments in `exported`, and the `S2DSTEP` observe wrapper in `retire`.
- PagedText and its law test are at their original content; the inherited S2DBT probe is removed.

## UPDATE 4 (probe6)

- S2DSTEP shows every `retire` step matches its own receipt exactly (heap == progress); the retire path is NOT the culprit. The stale `stage` label misled: the failing turn (specimen=1) is in `word_runner.close_store(&mut specimen)` (the Store close), which is the same area as the 127995-step close. probe7 adds `S2DCLOSE` per-step heap-vs-progress inside `close_store`.

## Dec 12 lane
- probe7 had no S2DCLOSE lines: every individual `close_original_effect_step` step matched its receipt (heap == progress). New probe `S2DACC` (per-turn sums of demand-quote heap, step heap, step progress) printed nothing in `🗑️generated/sc12-1.log`: demands and steps are fully receipted.
- Root cause of the (96928/85448) vs (14768/32696) mismatch: the diagnostic probe itself. The `s2d` BTreeMap + `format!` key in `close_store` allocated about 1.3 KB per step inside the turn's heap observation. With that probe removed (`sc12-2.log`), the heap assertion at owned-tests line 56 no longer fails; 2 of 3 tests pass (`registered_json_route_exposes_its_owned_serializer`, `registered_owned_json_accepts_the_actual_play_store_authority`). There is therefore NO unreceipted-allocation framework defect; the earlier "Store close allocates unreceipted" finding is refuted (probe artifact).
- Remaining failure in `sc12-2.log`: the 127995-step Backbone close (`advancing=127995`, last demand copy 1 / depth 7 under `phase=Backbone/active=true`). 127995 is ~ 2000 turns x 64 items = the whole turn stock, so this is a non-terminating cursor that reports progress each step, not 128 KB of byte work. Probe `S2DLOOP` (steps 5000, 5001, 60000) run `sc12-3.log` queued to see the exact repeating progress.

### Dec 12 lane, numbers (sc12-6/sc12-9; probes allocate nothing inside the turn, printed after it)
- The coordinator's check was right: S2DLOOP printed inside the turn allocated 168 B; later probes only write integers/Copy arrays inside the turn.
- The 127995-step close is NOT a loop. It is real finite work that exhausts the operation item stock (law fixture: stock items = 64 x userVisibleTurns = 128000; asserted equal in `Runner::new`, must not be raised). The last specimen starts with 6 displaced owners; steps then stall at 127995 because the stock is spent (turns afterwards perform zero items until maximumTurns 10000).
- Cumulative per step window (final specimen): at adv=31936 released 3.81 MB, copied 2.05 MB, zero-release steps 26611, 1-byte-copy steps 12663; at adv=63936 released 7.60 MB, zero 53281, onebyte 25382; at adv=95936 released 12.00 MB, zero 79637, onebyte 37774; at adv=127995 released 15.80 MB, copied 8.07 MB, retained capacity 3.08 MB, zero-release 106353 (83%), onebyte 50515 (39%). Rate is constant (about 123 B released per step): Displaced phase (6 owners) ends at about 83000 steps, Backbone phase is still running at 127995 with released still rising, so total need is above the stock.
- Attribution: 83% of the steps release nothing and 39% are exactly the 1-byte `right_started` flag flip of `RetirementFieldsPair` (`start_retained_close`, copy size_of::<bool>); most of the rest are the `Deferred` cold drops of scalar fields (`retirement_cold_bytes()==Some(0)`, one item each). So every field of every retired record costs one item for the field plus one item for the flag.
- Fix chosen: fold the maximal run of consecutive cold fields (their drops and the interleaved start flags) of a `RetirementFieldsPair` chain into ONE step with one exact receipt (copied_items 1, copied_bytes = number of folded flags, released = sum of cold quotes) and an equal quote in `next_demand`/`next_computational_work`.

### Dec 12 lane, fold implementation (value retirement)
- Edit: `🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs`: `ColdRun`, `RetirementCursor::cold_run/take_cold_run` (defaults None, Box forwards), `Deferred` quotes its cold drop, `RetirementFieldsPair::cold_plan/cold_run/take_cold_run/fold_cold` folds a maximal run of consecutive cold fields and the close-start flags between them into ONE step (copied_items 1, copied_bytes = folded flags x size_of::<bool>(), released = sum of the cold quotes), quoted identically by `next_demand`/`next_computational_work`, in both `step_with` and `reply_with`.
- Bound (after the coordinator's 3D report, panic "deferred original abandoned before terminal-empty"): the first version charged one work unit per folded part, which a caller funding fewer units than the quote never satisfies. Now (a) a run charges exactly ONE work unit, the same as the single cold step it replaces and as a whole cold derived struct already is; (b) the run stops before the field that would push its total release above `COLD_RELEASE_CEILING_BYTES`, decided by the owner alone (`cold_plan`); quote and step share that plan.
- Law (language-agnostic fixture `🎮️controlled/🧪️tests/🧫️fixtures/🧊️cold-run.json`, test `original_controlled_consecutive_cold_fields_retire_in_one_bounded_folded_step_with_an_exact_receipt`): record with scalar fields around a 160 KB field needs at most 4 steps more than that field alone, caller funded with ONE work unit; two cold Vec<u8> of 40000 B (sum above the ceiling) never quote or release more than the ceiling in a step; a zero-item grant makes no progress and no allocation; heap == receipt each step. Third-party cross-check not available for this internal accounting.
- Verified: `cargo test -p semio-framework-value-retirement --no-fail-fast` (own build dir, log `sc12-ret5.log`): every test binary ok, incl. controlled-retirement 17 passed.

### Dec 12 lane, end state
- Coordinator found the abandon cause in my fold (a nested LEFT pair quoting only a prefix is taken as finished by the outer pair, leaving a hot field behind) and took over the edits in `♻️retirement/🦀️.rs`; I stopped editing it. My fold law nests only on the right and cannot catch that; it needs a left-nested record with a hot second field.
- The 352 unreceipted bytes belong to `derived: _` in `Puzzle2dPlaySnapshot::retirement_seed` (another agent).
- All S2D probes are removed from `🦀️.rs` of the owned export tests (not recompiled after removal).
- NOT verified: owned-text with the fold (last 2D run sc12-9 is without it and still fails at 127995 steps), the 3D law (sc12-3d-1 queued with an older fold), any full green of the 3 owned-text tests. Verified before the nesting finding: retirement crate tests green (sc12-ret5).

### Dec 12 lane: diagnostic roster (32 vs 24 turns)

Trace of one never-started target (temporary eprintln, removed): turns were begin-close of the field preparation (3 bool = 3 B), then the cursor's own begin-close (1 B), then the cursor's close (9 B). The fixture value 24 was true when the preparation and cursor flags were one start; `RetainedFieldPreparation::begin_close_paid` started only its own flag, the cursor flag cost an extra turn, hence 4 slots x 8 = 32.

Fix: `RetainedFieldCursor::start_close_folded` (value retained-clone field) and `RetainedFieldPreparation::begin_close_folded_demand/begin_close_folded_paid` (starts both flags in one receipted step, 2 bool copied, admitted only when the grant covers the folded quote). Only the diagnostic roster calls the folded variant; `begin_close_paid` and `begin_close_demand` are unchanged because the nested list-editor diff law (`nested_list_deltas_cancel_cleanly_before_every_turn_on_vec_and_paged_rows`) stalled when I folded them for every caller (it quotes the separate steps).

Verified (fast lane, --locked): retained package `--lib` 38 passed, `original-diagnostic` 6 passed (empty_roster included, 24 unchanged), `original-work-grant` 5 passed; retained-clone contract package all test binaries ok. Not run: the retained package's other test targets (original-diff-receiving fails to compile for another lane's unfinished `preflight_retained_diff` change).
Possible 2D saving: any other caller of the field-preparation begin-close could use the folded variant (one step less per never-started field).

### Dec 12 lane: sc12-10 result (fold, 2D owned-text 3 of 3 passed)

Same specimen check: sc12-9 (no fold) had 11 close_store calls, ten with disp owners=0 and the last with disp owners=6; sc12-10 prints 11 S2DDONE lines, ten with steps=745 (the small specimens) and the last with steps=55291 (the large specimen). Same test, same close start (fresh Store close, owners=6) and the same end (Complete).

| | before fold (sc12-9) | after fold (sc12-10) |
|---|---|---|
| steps | 127,995 of 128,000, cut off (not the full need) | 55,291, finished |
| zero-release steps | 106,353 (83%) | 29,049 (52.5%) |
| one-byte steps | 50,515 (39%) | 79 (0.14%) |
| released bytes | 15.80 MB at the cut | 31.52 MB total |
Small specimens: 745 steps, 340 zero-release (45.6%), 22 one-byte, about 1,068,9xx B released.

### Dec 12 lane: record constructor work 9974 vs 9972
Commit 9c8a98ec234 (2026-11-26) added `backing: CloneBacking` to RetainedFieldCursor and raised `embedded_birth_work` 6 to 7; trace for Option<String>: equality 13, preparation 15 (was 14), field change 13+2*15+7=50, record +3=53, equality_box_work +1+2*4960=9974. birth.json baseWork 52/46/52 raised to 54/48/54 (coordinator approved); the close folds add no construction work.

### Dec 12 lane: original-diff-receiving retired, receipt law in same-source
Law added to same-source.rs (test file only): with auditing on, every product turn (`audited_run` around every `bank.run`) is observed by the test allocator and its requested/released bytes must equal the construction receipts the bank accepted in that turn (spent delta); at the end the allocator sums equal the receipt sums, and after the close the only live bytes are the committed text plus its sealed shell (fixture text length + sealedBytes = 59), owned by the published post. It replaces the old absolute `receipts` list and `finalOwned` 9514 / 9507 (tied to the old scaffold; the new Apply scaffold is 41,7xx bytes). The two inner observers of that test are skipped in audit mode (the audit covers the same equality per turn). Sensitivity: test `same_source_receipt_law_fails_when_one_construction_receipt_is_omitted` drops the first non-empty receipt of the run and must panic with the allocator-versus-receipt message (passes as should_panic). Old test file saved as 🗑️generated/original-diff-receiving.rs.deleted; file and its [[test]] target removed; fixture fields stay because receipts-oracle.test.ts and 🟦️.ts still read every one.
Whole retained package, all targets, fast lane: lib 38, original-diagnostic 8, original-work-grant 5, same-source-receiving 7 passed; no target fails to compile.
