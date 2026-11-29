# Details-tree regression after the D1 + `tree_window_indexed_rows` changes

## Root cause
`tree_window_indexed_rows` (the other agent's change) prices every built row with `surface_subtree_cost` and charges the records no nested window charged (`missing`, e.g. the `-xml-controls` column and the add section of an opened XML element, which `windows.within` builds without a container debit). What it cannot pay out of `nodes_remaining - nodes_reserved` becomes `tail`; a row whose `tail` does not fit in the rows left of its own window (`tail > seats - built - 1`) is dropped.

Windows are granted top-down, a window deeper in the chain is granted before the rows enclosing it know their `missing`. In the Details chain (xmlParts window 4, part 3, document 2, root 2, sheetData rows 20, row cells 8) the deepest windows take the whole ledger, every enclosing row then has `tail > 0` and is the LAST row of its window (`room = 0`), so it is dropped: the part row vanishes, the host sees fewer rows, re-files shorter requests and the chain oscillates (`fields>c61467:4` becomes `:3`, `CACHED B1` stays `null`). The same law broke `tests::a_nested_window_leaves_its_enclosing_row_its_own_price` (details crate): 0 of 2 rows materialised.

## Fix (tree window kit, `🪟️window-kits/🌳️tree/🦀️.rs`)
Law: an enclosing row always wins its own uncharged chrome over the windows nested in it; nested windows give way.
- `dues`: each row remembers (per window path + index, per render) what it needed beyond its nested windows (`missing`).
- `held`: while a row is built, the dues of the row itself and of its enclosing rows are held back from every nested window grant (`grant`, `grant_unreserved`), and nested rows pay their own `missing` only out of what is left above the held records (`unreserved = remaining - reserved - outer_held - extra`).
- A row that would be dropped (`tail > room`) is rewound (`mark` / `rewind`: node and item ledgers, seat reservations, window claims, viewport budget) and built again, at most `TREE_WINDOW_ROW_RETRIES = 3` times, with the dues learned from the failed attempt held. Nested windows then materialise a shorter bounded run, the ancestors keep their rows. The first attempt is byte-identical to the other agent's logic; trees without `missing` pay nothing (no key is built while `dues` is empty).
- The D1 hold in `seated` (`IMPLIED_ANCESTOR_RECORDS`) stays.

## Tests
- `🪟️window-kits/🧱️rich/🧪️tests/🦀️.rs` (crate `semio-plugin-window-kits-rich`, the tree kit's own test unit, new dev-dependency `semio-ui-contract-values` with `testkit` in its `Cargo.toml`):
  - `ancestors_whose_own_chrome_the_ledger_cannot_pay_stay_while_their_nested_windows_give_way` (4 nested requested windows under a section, 14 uncharged chrome nodes per level, the deepest asks for 60 rows): fails without the retry (`ancestor n1 kept its row`), passes with it; also asserts the whole tree is inside `TREE_WINDOW_BODY_NODE_BUDGET`.
  - `a_nested_window_leaves_its_enclosing_row_and_the_row_after_it_their_own_price` (kit-level copy of the details law).
- The old kit test unit `🧪️tests/🔬️app-window-kits` (crate `semio-plugin-tests-14`) still does not compile (106 foreign errors), so the tests live in the rich crate.

## Results
- `semio-plugin-window-kits-rich --lib` (private target, `details-rich-cargo.sh`): 13 passed, 0 failed.
- details crate `semio-s-artifact-stdio-contract-editing-details --lib` (`details-tree-cargo.sh`, private target because `repo cargo` refuses the crate: source boundary 271152 of 262144 bytes, already over before this work): 39 passed, 2 failed. The 2 failures (`every_spec_has_a_fixture_case_and_the_opaque_exceptions_are_still_opaque`, `every_spec_path_exists_in_the_artifact_snapshot_schema`: drawing/flow/animation snapshot schemas) are unrelated and foreign. Before the fix 3 failed; `a_nested_window_leaves_its_enclosing_row_its_own_price` is fixed; `opening_a_large_sheet_data_element_keeps_its_ancestor_rows_and_shows_its_rows` and the xlsx-shaped Details tests pass.
- `semio-s-artifact-stdio-xlsx-base --lib` (`repo cargo`, D1 laws included): 50 passed, 0 failed (also rerun with the final kit).

## Build and browser
- The wasm was rebuilt, published and activated three times (`details-rebuild-publish.sh`); the last build contains the final kit.
- Direct (non-`repo`) builds die with SIGTERM (`signal: 15`) at the `semio-hub-stdio-office` crate when they are started from a foreground Bash call and a later call arrives (the harness reaps the process group); started with `run_in_background` the same script succeeds first time.
- Browser runs against 6073 are blocked before any Details step: `open:formulas` fails (`windows=0`, no notice) for the rebuilt wasm. The first wasm carried another agent's `[LGUEST4-BIRTH]` / `l3d7` debug instrumentation in the guest runtime (`🧵️job/🛬️receiving/🎟️native-turn/🌱️birth`), the second does not, but the open still produces no window and no notice. Probe output (`details-open-probe.ts`) shows the shell's "Files on this device" list instead of a native file chooser in one run and nothing in another. This is outside the tree kit; it needs the owner of the shell/guest runtime changes (many foreign uncommitted edits in `🧵️job`, `🌱️value`, `ShellHost`).

## Browser runs (6073, rebuilt wasm with the final kit)
`e2e-features.ts en`, `de`, `e2e-journey.ts en`, `de`: all four fail at `open:formulas` (`windows=0`, 3 PASS: boot, settings-closed, locale; then `fatal` timeout). No Details step and no `large-sheet:*` assertion was reached, so neither the Details steps nor `large-sheet:bottom-row-reachable` (A90 or beyond) could be verified in the browser. `d1-features-trace.ts` stops at the same step, so `CACHED B1` was not obtained.

## Files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-window-kits/🦀️.rs` (unchanged in the end; a first draft of the test was removed again)
- ticket scripts: `details-kit-test.sh`, `details-rich-cargo.sh`, `details-tree-cargo.sh`, `details-rebuild-publish.sh`, `details-watch.sh`, `details-open-probe.ts`, `details-open-probe-csv.ts`; logs under `🗑️generated/details/`.
