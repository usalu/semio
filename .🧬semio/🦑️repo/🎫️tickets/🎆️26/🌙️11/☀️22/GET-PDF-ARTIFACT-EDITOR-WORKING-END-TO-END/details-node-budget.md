# Details surface node budget (snapshot-details, 129 > 128)

Status: NOT REPRODUCED at the details-renderer layer; no renderer change made. See 'Result'.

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

## Result (test runs against the unchanged renderer)
Test file: `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧪️tests/🧮️details-node-budget/🦀️.rs`, registered as `[[test]] details_node_budget` in `🧬️contract/📦️packages/🦀️rust/Cargo.toml` (+ dev-dependency `semio-ui-contract-values` with `testkit`). It moved out of the `editing-details` crate because that crate exceeded the 262144-byte source boundary (276999 bytes before the coordinator's split).
Command: `repo cargo --store=shared --configuration=prototype -- test --manifest-path ✏️s/🔌️plugins/🗄️stdio/Cargo.toml -p semio-s-artifact-stdio-contract --test details_node_budget -j3` (SEMIO_LANGUAGE=en).
Both laws pass on the unfixed renderer (`2 passed`, last run red11):
1. `a_details_body_never_presents_more_nodes_than_the_reconciler_admits`: PDF-shaped documents up to 200 objects x 30 entries, typed/untyped, EN/DE, source section, content-stream strings 4 KB..400 KB, source text 0.2..4.5 MB, 7 host request patterns (stride, rows 1..u32::MAX, offsets) x 3 passes; presented nodes always <= `UI_DOCUMENT_NODES` (128).
2. `a_deep_details_tree_never_presents_more_nodes_than_the_reconciler_admits`: recursive trees of depth up to 7, 2-pass-per-level re-requests of every revealed container, 4 request patterns.
Conclusion: the details renderer's own ledger (`TreeWindows`, row pricing by `surface_subtree_cost`, `charge_fixed_nodes`) keeps the body within 128 nodes for every shape tried; the 128 limit is a deliberate per-surface arena size and is not bumped.

## What the fault evidence says
- The fault's `nodes: 129` is `max_nodes + 1` (saturated in `⏭️cursor/🚶️cursor-step`, checked when the 129th node is admitted): the real body is >= 129 nodes, possibly far more, never exactly 129.
- `bytes: 3965557` at the 129th node means a few huge text nodes: text drafts and text-editor scenes carry their text as paged packed-text leaves (`paged_text_carrier`), so node count scales with text size.
- Hence the remaining suspects are outside what these laws build: (a) the real PDF snapshot (typed schema, variants, enums, templates) rather than the synthetic provider; (b) a producer other than `render_snapshot_details` writing into the `s.stdio.window.snapshot-details` surface (retained previous generation or a wrapper around the body after content edits); (c) the host's request set after edits. Next step: capture the failing body (log `presented_nodes` and the per-section node census in the PDF editor's `render` for body `s.stdio.window.snapshot-details`) from the real acceptance document and turn that census into the failing law.

## Files changed
- `🧬️contract/🧪️tests/🧮️details-node-budget/🦀️.rs` (new)
- `🧬️contract/📦️packages/🦀️rust/Cargo.toml` ([[test]] + dev-dependency)
- No renderer or framework source changed. `🗑️generated/details-node-budget` scratch logs removed.
- Noted: unit-cache reports the test unit peaking at about 2.0 GB (library budget 1536 MB); it should be carved or declared.
