# Optional batch Source preflight: rel6 correction

Rel6 compiled the production path but froze the version before this correction. The optional batch route currently checks the current turn grant and the native scope quantum, then calls `with_native_receiving_adaptive_exact_work`, which calls `refuse_impossible_receiving_need`. The latter compares the requested 4 KiB batch with the Source’s total remaining lifetime stock. A Source that can fund the next single parser action but cannot ever fund this optional batch can therefore receive a terminal ownership refusal instead of continuing on the already working one-action path. Even when total stock is large enough, credit held by another owner may make a batch temporarily unfundable. The recorded R5 stamped restore used the old one-action path and passed; its journey and console do not expose live free Source stock or grants during mutation parsing. The frozen rel6 run is required to determine whether its normal PDF Source encounters this issue; the Source-level counterexample is real independently of whether that browser run does.

The correction must happen before calling the optional exact admission. It is conservative: use only Source stock currently free, ignoring even credit already held by this same scope. The existing `OriginalReturnBudget::remaining()` subtracts holds, and `original_receiving_scope_headroom()` prices first-claim setup and both control rows for `OriginalNativeReceivingOutcome<()>`. If no admitted Source table is present, or any axis is short, skip the optional batch and execute the existing single-step path, which already handles decoder/table admission. Do not remove the exact quote, widen stock, consume a probe, or try a batch and then fall back after it has claimed or mutated anything.

## Staged product ranges

In `🔨️modules/🧵️job/⏱️context/🦀️.rs`, immediately before `with_native_receiving_adaptive_exact_work`, add a read-only helper of this shape. It must use the current free Source quote, not the turn ceiling or `total_stock()`:

```rust
/// 🪙️ Whether currently free Source stock can fund an optional exact batch and its first scope.
pub fn optional_native_receiving_funded(
    &self,
    quote: RetainedCloneGrant,
    minimum_work: u64,
) -> Result<bool, ValueError> {
    let Some(budget) = self.return_budget.as_ref()
        .filter(|budget| budget.get().is_bound() && budget.get().table().is_some())
    else { return Ok(false) };
    let (free, work) = budget.get().remaining()?;
    let (items, copy, control_work) =
        semio_framework_job_context_ledger::quota::original_receiving_scope_headroom();
    Ok(quote.maximum_items.checked_add(items).is_some_and(|n| n <= free.maximum_items)
        && quote.maximum_copy_bytes.checked_add(copy).is_some_and(|n| n <= free.maximum_copy_bytes)
        && quote.maximum_capacity_bytes <= free.maximum_capacity_bytes
        && quote.maximum_release_bytes <= free.maximum_release_bytes
        && quote.maximum_depth <= free.maximum_depth
        && minimum_work.checked_add(control_work).is_some_and(|n| n <= work))
}
```

The passed `quote` is the result of `invocation_extent(inner, 4096).0`, so its copy already contains the invocation reply handoff; add scope headroom only once. The minimum scope work is two units: one genuine action and the existing invocation handoff. The actual work offered by the existing adaptive method may be smaller than its 4,097-unit maximum and remains the only amount the inner effect may use. A checked-add overflow refuses the optional fast path. Since this method only reads an admitted budget it neither allocates a new owner nor reserves credit. `remaining()` errors propagate as Source failures.

In `🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️mutation/🦀️.rs::step_native_mutation`, keep the existing turn/quantum and headroom `funded` test. Just inside `if funded`, before `with_native_receiving_adaptive_exact_work`, call `cx.optional_native_receiving_funded(quote.0, 2)`. On `Ok(false)` fall through to the existing `let quoted=...` single-step block; on `Err(error)` store the original context failure and return. Only `Ok(true)` opens the batch scope. There is no await, mutation, or Source operation between the free-stock preflight and the immediate admission. The current checked retained grant, exact source quantum, Source-level exact physical admission, selected Work, receipt settlement and failure handling remain in place.

After applying, confirm the normal path also skips the batch if any of the current turn grant, Source quantum, table, free stock or minimal Work is too small. A false result must never mark the cursor failed or change the source identity, operation index, partial record frontier or output.

## Focused regression to mount in production test crates

1. Extract the arithmetic above to a private pure helper used by the Source-reading method. In `🧵️job/⏱️context/🛬️owned/🧪️tests/🦀️.rs`, test the language-neutral axis cases in ticket `history-optional-source.tsv`, with actual `original_receiving_scope_headroom()` substituted for the illustrative headroom in the reference fixture. Check exact equality and one-less on items, copy, capacity, release, depth and work, plus checked overflow. The ticket-only `history-optional-source.rs` passed the eight fixture cases; SQLite independently checked the same vectors. That standalone arithmetic test does not exercise a live Source.
2. In the native retained hydration fixture, construct a real original Source with enough stock for the current one-action quote plus control, but less free copy than the batch quote plus control. Observe one unchanged cursor frontier during the failed optional preflight, then at least one real single-action receipt and eventual equivalent typed forward/inverse output. Hold separate Source credit to reproduce the case where total stock is ample but currently free stock is not. Release it and assert a later eligible slice actually enters the batch path. Include a truly exhausted stock refusal separately, and verify any already-held scope remains on its original Source and is fully retired.
3. With enough free stock, compare the existing mounted `raw_pack_value_batches_paid_record_actions_without_changing_the_output` test’s single and batched output and turn counts. The paired `raw_pack_value_cancel_after_a_paid_batch_retires_the_partial_owner` and underfunded-copy assertion need a focused native run. Add the hydration fallback assertion above so this test does not only call the inner cursor directly.

The small ticket-only Rust predicate test passed with no Cargo lane. No production Source preflight or live fallback regression has been applied yet. Rel6’s Source files must stay frozen until staging completes; then apply these ranges as one coordinated batch and rerun the native tests and an exact browser capture. Browser timing, receipt equivalence, cancellation latency and Source-free headroom remain unverified.

The Source preflight and native tests were applied at 18:26 UTC after rel6 was cancelled. The same batch mounts the separate original-Source fallback regression from [HISTORY-LIVE-SOURCE-REGRESSION.md](HISTORY-LIVE-SOURCE-REGRESSION.md). Rel7 carries this source. Real native custody execution and the exact browser data paths remain pending capacity.
