# Identity table crate (design-history-capacity-1223 §2.2)

**State: written by reading. No Rust compiled or run. Connected to nothing. Not in the live tree.**

Patch: `identity-table-1223.patch` (7 new files, `patch -p1 --dry-run` passes on live). Workspace rows: end of `registry-rows-1223.md`.
Crate `semio-framework-replication-identity` in `🧰️framework/🔨️modules/📡️replication/🔗️causal/🌳️identity`.

## API
| Item | Use |
|---|---|
| `IdentityTable::new(budget)` | owns nothing until used; no `Clone` |
| `IdentitySearch::find(id)` / `::admit(id)` + `demands` / `step` | resumable; dropping it is cancel; new identities enter as `Missing` |
| `mark_state(handle, state)` | `Pending`, `Applied` (appends to the order), `Withdrawn` (marks only) |
| `wait(waiter, on)` / `wake(on)` | first-come queue per missing identity; an identity is queued once; the caller re-reads state and dependencies after `Woken` |
| `applied_at`, `order_len`, `state`, `pieces`, `handle`, `mark` | reads |
| `ceiling`, `headroom` | budget question before an edit is recorded; growth also refuses past the budget |
| `close_demands` / `close_step` | one block or page a step; `Drop` asserts nothing is left |

Every step takes the caller's `RetainedAllocationEffect`, is quoted by a `demands` call, and returns its `RetainedCloneProgress`. A grant one unit short gives `Blocked`.

## Choices and differences from the design
| Design | Here | Why |
|---|---|---|
| Record `{offset, len, state}`, 8 B | 12 B, with the place in the applied order | withdraw and re-admit must not shift or duplicate the order: a place is live only if its record points back |
| Arena entries length-prefixed | no prefix | the record holds the length |
| Insert over several steps (as in `history-id-check`) | search is stepped, the commit is **one** indivisible step (≤ 256 id bytes, record, one tree path, ≤ about 45 nodes) | abandonment at any step then cannot leave a half-balanced tree |
| Journal of new handles | handles are dense, so the journal is the suffix from `mark()`; discard = withdraw each | no storage |
| Ready queue | intrusive circular list, 8 B an identity, pages raised only when something waits | no allocation per waiter |

Not built: gesture `(id, n)` and member `(handle, pos)` (law 6), removal of an identity, any consumer.

Memory per identity (calculated, not measured): text + 12 record + 12 node + 4 order, about 68 B at 40 B text; +8 B where something waits; buckets 16 KiB once. Largest page 4,096 B.

## Laws and what ran
| Law | Test (not run) | Oracle (ran) |
|---|---|---|
| 1 sets under every order, withdraw, re-admit, abandonment | `deliveries_equal_…` (handles also against `indexmap`), `a_dropped_search_…`, `an_overtaken_search_…` | 10 cases agree; every delivery order equals a least fixed point. Abandonment is Rust only |
| 2 cost, spread and one bucket | `cost_grows_…` (10³, 10⁴, crafted 1,000 and 4,000); ignored: 10⁵, 10⁶ (bucket against `fnv`) | 6 cases agree |
| 3 grant and page bound | every step compares the receipt with the real heap; `refuse` denies each axis | - |
| budget refusal (part of 4) | `an_exhausted_budget_…` | - |

Comparisons per identity from the Python reference (a textbook AVL per bucket):

| identities | 10³ | 10⁴ | 10⁵ | 10⁶ | 1,000 in one bucket | 4,000 in one bucket |
|---|---|---|---|---|---|---|
| mean | 0.10 | 0.92 | 3.46 | 6.79 | 8.98 | 10.98 |
| widest | 2 | 4 | 7 | 10 | 10 | 12 |

Run: `python3 -I "🧰️framework/🔨️modules/📡️replication/🔗️causal/🌳️identity/🧪️tests/🐍️.py"` (about 1 to 2.5 min, mostly the 10⁶ case).
`rustfmt --emit stdout` parses both Rust files. The JSON schema of the fixture was not validated (no validator installed).

After registering: `repo cargo --lang=en --store=shared --configuration=prototype -- test -p semio-framework-replication-identity`.

## Look at these first when compiling
1. `pieces` (returned iterator's borrow) and the `first_live!` macro.
2. `Meter` asserts that each receipt equals the heap traffic, and the budget test that `allocated_bytes` equals what was requested.
3. `ceiling` reuses the header bound of `history-id-check`; the cost test is its only check.

## Review by reading (2026-12-23, patch regenerated, dry run passes, still not compiled)

Fixed: `a_dropped_search_…` closed its tables with the 7-byte copy grant (would be `Blocked`); `an_overtaken_search_…` expected 3 `Progress` steps where the third commits; `demands` quoted a page after the buckets were already raised; the commit quote was one node short; a block truncation recorded no work unit; `headroom` ignored order places left by re-admission.
