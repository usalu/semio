# 🔎️ Second review: refusal patch, changes since `review-refusal-2026-12-23.md`

Verdict: **build it**. Nothing found that blocks compiling it.

Method: read-only comparison of `/private/tmp/r10` with `r10-base`. No cargo, tsc or tests were run, so the compile result comes from reading signatures, imports, bounds, match arms and borrows.

## Claims
- (a) Kept-back rows: the writers and readers are gone in Rust and TS, and no `local_only` or `withhold_unshareable` use remains. Notes 1 and 2 cover leftover data.
- (b) Forward bytes only: the store, member fold, group admission and merge judge forward bytes. The actor still adds `inverse.payload.len()`, which is empty for store-made envelopes (as established in the first review).
- (c) The limit is handed down before `dispatch_emit_group`, the private child group (encoded children convert into it), and time-travel run and commit. No other member authoring path found.
- (d) Media import is judged in `admit_apply_batch_for_purpose` before the actor capture or the pages are taken.
- (e) `admit_sent_group` runs before the draft, config and window-config lanes on both dispatch paths. The private owned group returns before those lanes.
- (f) The MCP literals are fixed.
- Compile: `admit_sent_group` and `take_back_refused_transaction` sit in an impl whose bounds cover `OpBinary`, `Clone` and `ColdMutation`. `ValueError.message` compares with `&str`. The new `SpaceMember` method has a default and the macro forwards it.

## Notes, none blocking
1. TS `hub-outbox/🔁️restore`: durable rows written earlier with `localOnly: true` are still read. They are now restored and sent like any other edit, so "not read" does not hold in the browser. Only development data from the removed code can be affected. Clear the site data if a document keeps failing to sync.
2. `merge_persisted_history` returns `Err` for the whole pair when any operation the store lacks is over the limit. A folder log that already holds an old kept-back row therefore merges nothing into a shared document. This also affects development data only.
3. `supersede_inputs` sums the payload lengths, while the merge and the actor judge the encoded transition. A history edit within the encoding overhead of the limit is accepted locally and then refused by the actor.
4. Carried over from the first review: ToolRun finalize does not call `take_back_refused_transaction`. In `merge_persisted_history`, `self.event_log()?` still runs before `foreign.retire_unadopted()`.
