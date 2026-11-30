# Returned-read pump stall in `original_export_read_returns_under_exact_physical_grants` (2026-11-29)

Failure: `export/tests/unit:175`, after `terminal_is_empty(&work)` passed: 100000 `pump_returns` turns never drain `returned` / `issuer.returned_snapshot_read_count()`.

## What the pump does (read from code)
`pump_returns` (test file lines 44-65): with nothing active it quotes `issuer.returned_snapshot_read_retirement_demand()` (`StoreOwners`, `store-owners-retained-reads-and-retirements`: `snapshot_read_retirement_demand` = capacity `constructor_capacity_bytes`, depth 2, only when `has_returned()`), builds a grant of items 1 plus exactly that quote, and runs `take_returned_snapshot_read_retirement`. That function maps a `Pending` from `advance_returned_snapshot_read` to `Ok((None, default))`: a turn without progress looks identical to an empty queue, so the law loops 100000 times silently. Once an owner is active, the pump quotes `artifact_retirement_box_demands(owner, body)` and drives `artifact_retirement_box_close_step`.
The stuck step is therefore either (a) the admission (`advance_returned_snapshot_read`) answering Pending to the exact quoted grant, or (b) the active box retirement's close step answering Pending / zero progress for the grant it quoted. Which one, and the quote versus grant values, is NOT yet known: the law now prints `[returned-pump] active=.. count=.. quote=.. terminal_is_empty_work=..` at failure (test-side instrumentation, no production change). Remove it once read.

## Who changed what since HEAD 5176def11ec0 (read-only `git diff HEAD`)
- Unchanged: `🌱️value/📸️snapshot/👁️read/🦀️.rs` (`advance_returned_snapshot_read`) and `store-owners-retained-reads-and-retirements/🦀️.rs` (the pump entry points and quotes).
- Changed (peers, uncommitted): `🌱️value/♻️retirement/🎮️controlled/🦀️.rs`: `ErasedControlledRetirement::step_original` now calls `ErasedSnapshotRetirement::close_original_step(self, original, body, &mut effect.nested(grant))` instead of the previous direct form, `step_original_into` gained an explicit forwarding body, and a stray `debug_l3d7_step` stderr helper was added; `♻️retirement/🦀️.rs`: `PagedList` gained `retirement_cold_bytes` / `retirement_cold_release`; `✨️derive`, `🧬️retained-clone/🧬️contract/🏗️record-cursor`, `📦️paged`: grouped-enum derive and cursor edits.
- Most suspicious for a box retirement that returns Pending without progress: the `step_original` re-routing through `effect.nested(grant)` (a nested effect re-quotes the grant; a retirement whose quote is exact would see a smaller nested budget). This is a candidate only; no run confirms it.

## Comparison with other laws
- `export_terminal_handoffs_charge_the_original_turn` and `export_retires_the_original_segmented_transport` (same file, same `pump_returns` at line 131 and 173) pass in `g28-a5-r1-a1.txt`; they never leave a returned read outstanding at the end, so they do not exercise the failing tail.
- `export_document_downloads_a_real_pdf_of_the_document` and `import_svg_requests_a_file_and_replaces_the_document_with_the_parsed_svg` pass: the full mounted close (including the returned read through the real store) works there. So the stall needs the test's hand-built `Store` with `funded` grants, not the mounted harness.
- Not mine: my `ExportProducer::close_demands` depth change is in the owned serializer job and is not reached by this law (it drives `Work` only); the carve only changed generics and a UFCS `terminal_is_empty` call.

## Relation to the old blank-switch lease wait
Not shown to be the same. The blank-switch stall (`blank-switch-stall-2026-11-26.md`) was the displaced store's snapshot read held by a mounted scene cleanup (a wait on a lease that is outstanding, `snapshot_read_leases_await_return`). Here `terminal_is_empty(&work)` already holds and the lease has been returned (`has_returned()`), so the wait is on the pump's own retirement step, a different branch (`take_returned_snapshot_read_retirement` / box close step) of the same lease machinery. Same module family, different path.

## Next step (no production edit yet)
Read the `[returned-pump]` line from the next step-(a) run: `active=false` with a non-zero count and a depth-2 quote means admission answers Pending to its exact quote (look at `returned_admission_demands` versus `advance_returned_snapshot_read`); `active=true` points at the box close step and the `step_original` re-routing above. Patch file only after that evidence.

## Calling-convention check (read-only, 2026-11-29)

Verdict: **same convention, root cause still unknown**.

- Our pump (`pump_returns` in the export `Work` law and in `owned/tests`): admission with a grant equal to `returned_snapshot_read_retirement_demand()` (depth 2) through `take_returned_snapshot_read_retirement(effect)`; once an owner is active, grant = `box_demands(owner, body)` and step = `artifact_retirement_box_close_step(active, body, effect)`.
- Framework: `box_demands` quotes `owner.next_demand(body)` with depth + 1 and `box_close_step` checks `maximum_depth >= box_depth(owner)` (= `next_depth_demand() + 1`): quote and check agree, so a direct pump with the exact quote is valid. The framework drives the same box close under a parent frame (`🌱️value/📸️snapshot/👁️read/🔗️source` line 62, `🔌️plugin/🪆️child/♻️child-retirement-and-return-pump` lines 77-90) with `effect.nested(child)` where `child.maximum_depth = grant.maximum_depth - 1`: the parent frame occupies one level of its own quote, which our direct pump has no parent for. The store's own law (`🏪️store/🧪️tests/🌆️bin-02/🔬️unit` line 525-533) pumps the returned retirement directly through `retirement.close_step(...)` with a grant from the retirement's own `next_*_demand`, not through `box_*`; this is the other direct form and I did not find a documented requirement to use either one.
- Different from ours (candidate, unverified): the framework quotes the child admission demand inside a parent whose depth already includes the frame; our law grants depth 2 with no parent. If `advance_returned_snapshot_read` now needs depth 3 under a direct caller, the pump would stall exactly as seen (Pending mapped to `(None, default)`). The `[returned-pump:*]` prints will show quote 2 versus the grant and a zero receipt if so.
- Since HEAD (current `git diff HEAD`): `♻️retirement/🎮️controlled`: `step_original` is a reformat of the same `close_original_step(self, original, body, &mut effect.nested(grant))` call plus an explicit `step_original_into` forwarder: no semantic change, so my earlier suspicion of that edit is withdrawn. `✨️derive/🧬️retained-clone`: new `#[retire_owned(recursive)]` attribute with a thread-local depth guard (cold quote only, not the close step). `🧵️job/🏭️construction`: the constructor close quote now charges failure bytes only when a failure is untaken-and-taken (`take_failure_bytes`) and `close_items` was removed: this changes the quote of constructor close frames and is the only edit I could tie to job close accounting; I did not connect it to the returned-read drain.
- Block/Writer pumps: I did not find their ported pump code in the tree under that name; no comparison made (unknown).

## Guard walk and the mis-quote (read-only, 2026-11-30)

Printed by the pump laws (w2): `active=false count=1 demand={copy 0, capacity 2736, depth 2} grant={copy 0, capacity 2736}`, receipt all zero, 200000 turns.

`take_returned_snapshot_read_retirement` (`🏪️store/⚙️engine/🧱️store-components/📥️lifted/🏪️store/🏗️store-owners-retained-reads-and-retirements/🦀️.rs:~308`) -> `advance_returned_snapshot_read` (`🌱️value/📸️snapshot/👁️read/🦀️.rs:913`), guards in order with the values the pump presents:
1. `has_returned()` (store method, line 308): true (count = 1).
2. `effect.grant().maximum_items == 0` (line 919): items 1, passes.
3. `active.is_some()` (line 920): false.
4. `!registry.has_returned()` (line 921): false.
5. `admit_returned_root` -> `try_admit_one_returned` -> `admit_one_returned`: lock acquired, returns the closure result; Busy would also answer `Progress(default)` (line 909), not seen in the prints (a non-busy lock is the normal case here).
6. `ArcRootRetirement::admit` (`🌱️value/♻️retirement/🔗️arc-custody/🏭️factory/🌳️root/🦀️.rs:63`), line 68: `retained_clone_grant_admits(effect.grant(), Self::admission_demand())` with `admission_demand()` (line 55) = copy `size_of::<Option<Arc<P>>>() + size_of::<Option<RootIssuer<P>>>() + size_of::<Self>() + size_of::<Option<Retired>>()`, capacity `size_of::<Self>()`, depth 1. With `size_of::<Self>()` = 2736 (the quoted capacity) the copy requirement is about 2736 + 8 + 16 + 16 = 2776 (the three small terms are estimates; `Self` is exact from the quote). **This is the first refusal**: `grant.maximum_copy_bytes (0) >= demand.copy_bytes (about 2776)` is false, so the function returns `done(Ok(Progress(default)), 0)` silently.

Arithmetic per axis (quote of `snapshot_read_retirement_demand`, store-owners file lines 299-302: `{capacity: constructor_capacity_bytes() = size_of::<Self>() = 2736, depth: 2, copy 0}`, versus the admission above):
- items: grant 1, needs 1: fits. depth: grant 2, needs 1: fits. capacity: grant 2736, needs 2736: fits. release 0 / 0: fits. copy: **grant 0, needs about 2776: short by about 2776**.
So the quote omits the copy currency of the root admission; any caller that funds exactly the quote can never admit a returned read, and the refusal is a silent `Progress(default)` that the caller cannot tell from "nothing to do".

History: the quote's body dates from 8f91299152ce (10-19, copy-less); the copy term of `admission_demand()` came with 8fdb3e10b975 (11-10 01:12, the same commit that introduced `invoke_original(.., None, ..)` in the authoring wallet). `♻️retirement/🔗️arc-custody/🏭️factory/🌳️root/🦀️.rs` itself was last touched 3cde99d423d7 (11-18); the store-owners file 4f7062f9aee3 (11-28) without changing the quote. So the mismatch exists since 11-10, not from the last hours.

Who else uses the same quote:
- `🔌️plugin/🧵️instance/📄️docs/📥️staging/🚪️ingress/🦀️.rs:33` quotes `returned_snapshot_read_retirement_demand()` to check the turn's grant, then takes under the turn grant (copy ceiling 1,048,576 in the browser, `INTERACTIVE_COMPONENT`), so a copy-less quote passes the check and the admission gets enough copy from the grant.
- `🔌️plugin/🪆️child/♻️child-retirement-and-return-pump/🦀️.rs:88-90` builds its own child grant (`grant.maximum_copy_bytes - parent_copy`, depth - 1) from the turn grant, not from the quote.
- The maintenance ladder funds by `plugin_grant_funds(demand, grant)` where `grant` is the REMAINDER of the turn after earlier spends (`unfundable-demand-2026-11-24.md` section 1); a copy-less quote passes that check even when the remaining copy is below about 2776, and the admission then answers `Progress(default)` for the rest of the turn: a silent yield with no fault, which fits "fuel burns one per turn, nothing retires". This is the one production path where THIS quote could matter, and it is unverified.

What would contradict it as the cause of Demo->Blank and PNG/importSvg: (1) the passing sibling laws and the mounted PDF/SVG/DXF exports retire their returned reads (they pump with wide grants or the real turn grant); (2) the production pumps above grant copy from the turn, not from the quote; (3) PNG and importSvg show `prod=false` at the Worker stage BEFORE any returned read exists (a read is returned only at close). So the mis-quote explains the four native laws exactly (they grant exactly the quote) and is a candidate for ladder starvation, but not for the PNG/importSvg first stall.

## Smallest patch (not applied)
Make the quote name the copy the admission requires, from the admission's own function (`🏪️store/…/🏗️store-owners-retained-reads-and-retirements/🦀️.rs:299-302`):

```rust
    pub fn snapshot_read_retirement_demand(&self) -> semio_framework_value::RetirementDemand {
        let admission = ReturnedSnapshotReadRetirement::<P>::admission_demand();
        semio_framework_value::RetirementDemand { depth: admission.depth.max(2), ..admission }
    }
```
(`admission_demand` is `pub` on the root type; keep depth 2 because the lease frame sits one level above the root frame.) Law (framework store tests next to the pump, or the export pump itself): after `take_returned_snapshot_read_retirement` under `grant(quote)`, `assert!(receipt != Default::default() || issuer.returned_snapshot_read_count() == 0)` for the first turn, so a quote that cannot fund its own admission fails at turn 0 instead of after 200000 silent turns. The silent `Progress(default)` of line 68 should additionally become a typed refusal when the grant covers the QUOTE but not the admission (safety net, same idea as P1 of the unfundable-demand note).
