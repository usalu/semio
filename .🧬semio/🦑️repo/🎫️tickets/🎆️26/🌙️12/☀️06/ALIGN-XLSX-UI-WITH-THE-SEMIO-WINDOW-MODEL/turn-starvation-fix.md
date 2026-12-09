# Turn starvation fix: a pending command page no longer starves the typed-operation continuation (2026-12-07)

## Design

Cause: under the interactive grant (64 retained items per turn) a still-pending `MediaIn` page is re-offered each turn by command ingress, which runs before the typed-operation continuation, and spends everything it is offered (about 54). The continuation was entered with 10 items, equal to the receiving-scope headroom, and `publication_turn_funds_step` needs strictly more, so no step was ever funded.

Chosen design: a guaranteed reserve taken BEFORE command ingress and released right before the continuation (not "continuation first").
- Continuation first would hand the continuation up to the whole grant and starve ingress, which is the interactivity requirement. A reserve bounds both sides: ingress keeps `grant - reserve`, the continuation keeps `reserve`.
- Size, no magic number: `original_receiving_step_items() = original_receiving_scope_headroom().0 + 1`, the least phase grant `publication_turn_funds_step` accepts, i.e. the declared receiving-scope demand plus the one item a step posts.
- Taken only while a typed operation is runnable (`plugin_typed_operation_turn_reserve`), so an idle instance's ingress keeps the full grant.
- `retained_items_held_back(available, reserve) = reserve.min(available - 1)`: ingress always keeps at least one item.
- Mechanism: `StepContext::reserve_retained_items` narrows the context's own retained policy (the existing `retained_policy` axis, so every `retained_grant()` consumer sees it, across awaits); `release_retained_reserve` restores the previous policy.
- Not covered: fuel (`fuel <= scope_work`) is not reserved. The measured signature was items only.

## Changes

- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`:155-160 `RetainedItemsReserve`, `retained_items_held_back`; 576-584 `StepContext::reserve_retained_items` / `release_retained_reserve`; export on the line 102 `pub use`.
- `.../⏱️context/🪟️facade/🦀️.rs`:31 re-exports.
- `.../⏱️context/🛬️owned/🦀️.rs`:46 `original_receiving_step_items`.
- `🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`:294 `plugin_typed_operation_turn_reserve`.
- `.../⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`:28 reserve before ingress, :95 release before the continuation.
- Law: `.../📬️publication/🏃️mounted-run-and-pump/🦀️.rs`:76 `a_pending_command_page_and_an_admitted_continuation_both_progress_under_the_interactive_grant`, fixture `.../🏃️mounted-run-and-pump/🔣️.json` (language-neutral cases: page spends all but the scope headroom, spends everything, spends little; plus the reserve-off case that reproduces the stall). Asserts: reserve is exactly one funded step, ingress is never starved, every pending turn funds a step, page and continuation both complete within the bound.
- Harness (root cause of the empty save): `✏️s/.../📕️xlsx/.../🌉️transitional/✏️editor/🧪️tests/🔬️media-in/🦀️.rs`:93 `shard_host_load_document`, :215 take of the load effect, :276 optional dump `SEMIO_XLSX_NATURAL_SAVE_DUMP`.

## MediaOut saw genesis: diagnosis

Not an effect-ordering defect of the framework. The natural-port import is a reserved typed operation whose settlement publishes a whole-document load effect (`LoadOperationDocument`, with `LoadDocument` for plain commands) AFTER the command page completes. The harness (a) matched only `LoadDocument`, so it never saw the typed-origin variant, (b) stopped at `CommandComplete`, before the operation settles, and (c) never played the shell's half (`LoadDocumentArchive`, poll, acknowledge). The instance therefore still held its birth document. Fix at the root of the test premise: after `CommandComplete`, keep turning (shell acks) until the load effect appears, apply it through `DocumentArchiveLoadHost` exactly like the shell, then `MediaOut`. `load_documents <= 1` was vacuous before (it matched the wrong variant) and now counts both.

## Verification (exact)

- `xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-transitional --lib`: `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 51.63s` (includes `media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` and `natural_media_save_reopens_the_same_workbook`; the media_in subset alone: 6 passed in 15.98s).
- openpyxl (`openpyxl-compare.py`, `uv run --no-project --with openpyxl python -I`): saved `🗑️generated/saved.xlsx` vs `💰️budget.xlsx`: sheets `['Data','Notes']` both, cells 12 and 1 both, `EQUAL`.
- Base lib: `test result: ok. 24 passed; 0 failed`. Strict lib: `test result: ok. 29 passed; 0 failed`.
- Pump crate `root-cargo.sh test -p semio-plugin-instance-typed-ops --lib`: `test result: ok. 10 passed; 0 failed` (law included; ran before the harness-only edits, framework code unchanged since).

## Notes

- Disk guard waited several times (25 to 28 GiB); I deleted only rebuildable build-script outputs of unrelated crates under `.cache/b/tmp/xlsx-align/build/debug/build` (hub, renderer, ui, semio-* stdio apps, os-*), nothing in use.
- No cx-level unit test for `reserve_retained_items` (no light StepContext fixture in that crate); it is covered by the interactive-grant MediaIn law and the pure-function law.
- The other agent's `[stallprobe]` eprintln probes and `publication_turn_funds_quote` hand-back in the pump file were left intact.
