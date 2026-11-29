# Details surface node budget (snapshot-details, 129 > 128)

Status: in progress. Red result against unfixed code pending (queued run `🗑️generated/details-node-budget/red2.txt`).

## Where the limit lives
- `max_nodes: 128` = `UI_DOCUMENT_NODES` (`🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json`, `documentNodes`). 128 is a deliberate per-surface arena size, not a wrong constant; no bump.
- The details body ledger is `TREE_WINDOW_BODY_NODE_BUDGET = 128 - 1 - treeFixedHeadroom(24) = 103`, spent by `TreeWindows` (`🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`).

## Static trace (detail_node vs ledger)
- Containers (`tree_window_*section/item`) debit their own node via `debit_container` unless nested in an enclosing row closure (`is_nested`, path non-empty).
- Every row built by `tree_window_indexed_rows` is priced AFTER the build with `surface_subtree_cost`; `missing = records - 1 - charged_children` is debited by the enclosing loop (`windows.debit(missing - tail)`), refused (`tail` > seats left, retried, then dropped) when unpayable. So everything inside a row, including `item_controls` (also pre-charged by `charge_fixed_nodes`) and `collection_controls` built under `windows.within`, is already charged exactly once by the row that contains it. The suspicion "collection chrome is uncharged" is therefore NOT supported by the trace: chrome is only uncharged when it sits outside any row, i.e. directly under the tree root.
- Outside-row nodes: the tree root (1, reserved by the `-1`), the source section and the fields section (charged by `debit_container`, unconditional).
- The row loop can overdraw: `debit(missing - tail)` is unconditional once the row is accepted, and `grant`/`grant_unreserved` read `nodes_remaining() - held`; overdraw is bounded only by `treeFixedHeadroom` (24).

Empirical result (test `a_details_body_never_presents_more_nodes_than_the_reconciler_admits`, file `✏️editing/🪟️details/🧪️tests/🔬️unit/🧮️node-budget-laws/🦀️.rs`) decides which of these leaks; see sections below once it has run.

## Second pass of the static trace (while the details crate is being split)
- Test moved out of the over-size `editing-details` crate (276999 of 262144 source bytes, refused by repo before the compiler) into the contract crate as integration test `details_node_budget` (`🧬️contract/🧪️tests/🧮️details-node-budget/🦀️.rs`, registered in `🧬️contract/📦️packages/🦀️rust/Cargo.toml`).
- Unfixed `tree.rs` kept for the red proof: `🗑️generated/details-node-budget/tree.unfixed.rs` (copy of `🪟️window-kits/🌳️tree/🦀️.rs` before any edit; none has been made).
- Overdraw audit of `tree.rs`: (1) `debit_container` is unconditional but a no-op for every container built inside a row closure (`is_nested`), so in details it only applies to the two top-level sections (source, fields): at most 2 records, well inside the 24-record headroom. (2) Row loop: `debit(missing - tail)` is bounded by `unreserved`; the shortfall `tail` shrinks `seats` instead of overdrawing, and `lazy` rows require `tail == 0`. (3) `charge_fixed_nodes` is refused with `ui.fixed-capacity` via `try_debit_row_chrome`. No unconditional overdraw that could reach 25+ records was found, so no speculative edit was made: the ledger arithmetic alone cannot yield 104 + 25. The overflow therefore comes from either a row accounting gap exposed only by a specific shape, or from records outside the ledger (a wrapper node above the body in the real surface). The red run on `details_node_budget` decides; the fix is written only after it.
