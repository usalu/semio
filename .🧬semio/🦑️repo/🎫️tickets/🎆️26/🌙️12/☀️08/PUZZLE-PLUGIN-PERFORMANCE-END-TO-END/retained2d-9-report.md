# retained2d-9: funded keyed list diff apply (Phase 4, framework only)

## Built
- `ListDeltaView` (crate `semio-framework-mutation-diff`): borrowed positional view of a list delta (removed/moved/inserted/modified keys, indices, rows, patches). The framework `list_delta!` macro (native arm) implements it for every generated delta. Placed in mutation-diff, not list-delta, so retained needs no new normal dependency edge (that would have required about 200 plugin `Cargo.lock` edits under `--locked`); `semio-os-list-delta` is only a retained dev-dependency (`🧰️framework/Cargo.lock` only).
- `RetainedListEditor` close turns need neither store nor plan: `close_demand`, `close_work_demand`, `advance_close`.
- `RetainedListDiffApply<R,S,D>` (`🪜️list-editor/🔀️diff/🦀️.rs`), a `RetainedDiffApply<S,D>` for any `RetainedListStore` row whose delta implements `ListDeltaView`; declared per delta with `retained_list_diff_fragment!(Delta,Row,Store)`. `RetainedKeyBytes` supplies one key byte per funded turn (impl for `String`, `u64`).
  - Preflight (one quoted turn per byte/step, exact cold codes and messages): removed and moved keys at their base index, duplicate removed/moved, after-list slot validation (`RetainedListPlan::validate`), inserted-key uniqueness against surviving base rows and other inserted rows, modified-key existence. A refusal runs the funded diagnostic child and yields one Fatal message.
  - Commit: inserted rows come from funded clone children (`RetainedFieldPreparation`, source projected from the diff row), moves/removals go through the funded editor, modified rows are patched in place at their final index (`RetainedRowPatchApply`), every child closes before the next.
  - Close: patch, field, editor, diagnostic, messages in order, each quoted exactly.
- Laws (`🔀️diff/🧪️tests/🦀️.rs`) on a `Vec<Row>` and a `PagedList` row with generated `list_delta!` deltas: post state equals cold `commit_onto` for every frozen list-plan case (plain and patched) and sampled small deltas; refusals equal cold code and message and leave the list untouched; every preflight and commit turn is denied without effect by each one-short grant; cancel before every turn of every frozen case closes cleanly with zero heap on owner drop.

## Documented limits
- A patch that rewrites the key of its own row (cold `identity-change`) cannot be seen before it is written; not reproduced in preflight.
- Row reads in scans over a `PagedList` are not metered per page.
- Duplicate base keys are assumed absent (the cold algebra assumes it too).
- `close_original_birth_demand` is not implemented (native rows never need Birth).
- `plain_list_delta!` is not covered (no modifications; no `ListDeltaView` impl).

## Task 6: original-control row (route 201 and its recover path)
Not reachable in this harness. The only rows that require the original close controller are those retired through `NativeDecodeRetirementRecipient`, which is identity-bound to the recipient installed in the controller and therefore exclusively borrowed during the loan; a row owned by the list never has terminal-empty recipients that require control. The existing editor test `alias_rows_retire_under_the_original_close_loan...` already exercises the editor's own routes 200/201 with alias rows; the list diff apply forwards the loan and routes 2, 5, 8, 10 to the same children, so those routes are covered by construction but cannot be driven through `RetainedDiffOwner` without an original controller the owner does not issue to a plain list.

## Debugging notes worth keeping
- `RetainedFieldPreparation::default()` and `RetainedDiagnosticPreparation` are not terminal-empty: a fresh field must be created lazily and closed exactly once; resetting a closed field to default makes closure loop forever.
- A diff apply that `commit_requires_reply` must be committed through `commit_into` / `commit_handback_into`; post identity needs the handback from `PostFixture::access(Mutable)`.
- Allocating debug output inside a measured turn breaks the heap equality assertions.

## Gate
See the end of this file.

Framework retained `--lib` (gate.log, 2026-12-10 03:15): 33 passed, 0 failed, including the 4 new `diff_laws` tests and all earlier list-editor tests. The module is wired into the non-test lib (no cfg gate) and compiled in that build.
