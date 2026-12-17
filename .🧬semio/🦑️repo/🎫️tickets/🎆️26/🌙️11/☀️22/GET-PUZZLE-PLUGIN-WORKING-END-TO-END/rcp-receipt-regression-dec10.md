# Receipt Regression (2026-12-10), interim

## Status
Root cause NOT yet isolated. Fix not made. Guest not rebuilt (build queued, see below).

## Findings
- The refusal is raised in `collect_original_publication_receipts` (`reactor/turn/reconcile-drive-and-publication-receipts`). Window posted effects (`bind_window_posting`, recipient progress delta) exceed the family full receipt (pump `spent`, `publication_ownership_progress`).
- Native law `original_node_emission_publishes_and_undoes_with_exact_receipts` reproduced (lane `.cache/s/rcp`, 3500 MB, script `rcp-native-tests.sh`, log `🗑️generated/rcp-law.log`): fails at heap law, turn 0: observed (87517, 48400) vs paid (59623, 34195). This is the known unfunded 2D preparation (inverse, `apply_diff_cold`, `prepare_one_item` return `RetainedCloneProgress::default()`; see performance ticket `fund2d-report.md`, `heap2d-report.md`). It exists at HEAD (Dec 7) and is a test-only heap observer law, so it is probably NOT the same defect as the guest refusal: the guest has no heap observer.
- The native fixture path does not call `collect_original_publication_receipts`, so no native test covers the guest refusal. A reactor-level native law for an editor edit is missing.
- Candidate shared changes since Dec 8 13:00 (by mtime and diff vs HEAD): retained-clone engine refactor Dec 9 17:57 (selection/captured sources in box/option/record-cursor, inline leaf clone Dec 9 10:40-10:48), job context receiving admission floors (Dec 8 13:26/15:15), pump quote gate (Dec 9 07:00), durable-group (Dec 9 08:33/14:04). None confirmed.

## Diagnostic added (kept, useful permanently)
`reconcile-drive-and-publication-receipts/🦀️.rs`: the refusal message now carries the family, the full receipt and the received effects per axis. Edit is the only source change.

## Pending
Snapshot build `claude-build-retry.sh 🗑️generated/rcp-wsp-build.log 5000 wsp-check-wasip2.py --source-stamp 🗑️generated/rcp-stamp.tsv` is queued behind two other capacity grants (3500 and 6500 MB). Once linked, run `wsp-verify-wasip2.py --source-stamp ... --build-log ...` or `claude-rerun-scenario.sh` on the transpiled output; the editor-2d-en-lifecycle log will print the axis numbers, which identifies the producer.

## Touched files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs`
- created `rcp-native-tests.sh`, `rcp-receipt-regression-dec10.md`, `🗑️generated/rcp-law.log`, `🗑️generated/rcp-wsp-build.*`

## Update after the coordinator's static analysis
- Cause (about 75 percent, see `rcp-static-analysis-dec10.md`): the Dec 9 worker-carry in `publication_turn_admits_next` put the uncounted mounting unit and the receipt-bearing worker unit into one window. Reverted in `stall-witness-and-unit-advance/🦀️.rs` (in tree since 19:25).
- Build: my retry chain (PID 2804051) was still queued behind other grants and its python had not started, so no snapshot existed yet. I kept the chain rather than requeue: the snapshot is taken at admission and therefore includes the fix and the diagnostic message. Log `🗑️generated/rcp-wsp-build.log`, stamp `🗑️generated/rcp-stamp.tsv`. Verification (`wsp-verify-wasip2.py --source-stamp 🗑️generated/rcp-stamp.tsv --build-log 🗑️generated/rcp-wsp-build.log`) has NOT run; no 20/20 result yet.
- Regression test added (not yet run, no native build admitted): `a_window_binds_the_family_receipt_only_when_no_direct_posting_shares_it` in `reactor/🏃️runtime/🧰️ops/🧪️tests/🦀️.rs`. It pins that a single-producer window binds a posting within the family receipt and a mounting-plus-worker window does not. The full reactor-level drive through `advance_typed_operation_output_with_leftover` is still unwritten.
