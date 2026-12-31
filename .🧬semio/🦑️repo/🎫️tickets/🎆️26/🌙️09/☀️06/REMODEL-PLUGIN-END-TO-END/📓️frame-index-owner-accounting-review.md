# Frame index owner accounting preflight

Read-only review of the staged `🎁️products-and-outbox/📊️frame-index-admission.rs`; no compile or product edits.

The reserved append quote currently adds only `2 * size_of::<u32>()` to its parent CONTROL. `PagedList::push_reserved_source_demand` quotes the payload, the original donor slot and two `usize` placements; its exact copy demand is larger. Compose the child quote and work demand with the separate parent charge instead of approximating it. This matters when an exact grant is used.

The sort and append branch charges work before fallible `push_reserved`, `cursor` and cursor advance paths. Bare invariant errors in those paths do not carry retained progress for prior parent/child placements; preflight failures before physical movement or report the actually completed retained progress. The PagedList reservation failure converter does propagate the child allocation and copy receipt together with parent control.

The cursor handles unordered unique indices by sorting a paid paged copy, including nonadjacent duplicates; the no-allocation monotonic fast path catches adjacent duplicates. Deriving `RetireOwned` leaves the paged storage under the caller's controlled retirement; its execution and cancellation law still require native verification.

## Revised owner recheck

The owner now composes `push_reserved_source_demand` and its work demand with parent control, and drives the append through `push_reserved_effect` with the nested grant. `parent_error` preserves any child retained progress while adding the charged parent control receipt; the sort cursor advances before a swap. These changes address the two issues identified above in the examined source. No further concrete accounting issue was found in this narrow static pass. Native execution and controlled close remain unverified.
