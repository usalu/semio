# Conflict history sweep (process3d) report

## Symptom
`unit_tests::quick::conflict_history_edits_end_to_end` panicked in `close_registered_fixture_app`: a child-root retirement
needed `release_bytes: 3648` while the remaining grant offered 943.

## Cause
Not a framework grant bug and not an oversized retained item. `assert_history_conflicts_resolve` runs the whole sweep under ONE
original caller whose total stock is fixed (`caller.json`: `maximumReleaseBytes` 536870912 = 512 MiB). `original_source_total_grant()`
is that stock minus everything already spent, so 943 was simply what was left after the sweep had burned the rest.

The sweep walks derived cases (every committed mutation fixture applied to the initial document and to each example) until one
blocks downstream. Per-case diagnostics (temporary `eprintln`, removed) showed that for process3d none ever did:
every step-scoped fixture is refused or a no-op on the initial/example documents, and every applied one ("blocks nothing") costs about
46 MiB of released bytes (the 3D documents are large), so the 12-case cap spent more than 512 MiB and the stock ran dry mid close.

Why no case blocked: with the derivation tree every `ProcessStep` has an `input` piece that may be consumed once. The only fixture that
produced a downstream conflict (`create-step`, whose inverse `delete-step` is blocked once the create is withdrawn) has
`input: "stock"`, but the initial timber document and the drilled-plate example already consume the stock with their first step, so the
diff is refused (`mutation.input-consumed`) and the inverse is empty. The committed fixture case itself was never picked up either: its
`before` snapshot only existed as JSON, which cannot carry composed children (stock-brep / steps-flow), and the law only loads committed
cases from `⬅️before/🗣️.dsl.semio`.

## Fix (process3d fixture data only, law untouched)
A committed fixture case is picked up by the law only when its `before` snapshot exists as `snapshot/before/dsl.semio`
(composed children survive only in the DSL). First attempt: the DSL twin of `create-step/accepts` (create on an empty timeline, its inverse
delete-step is blocked when the create is withdrawn). `conflict_history_edits_end_to_end` went green in 10 s (was a 110 s panic),
but `history_edits_end_to_end` then failed: a committed create-step is the only leaf offering a boolean control and the generic
editor accepts none of its edits, so the census demanded a boolean proof it could not give. That DSL was removed.

Final fix: the DSL twin of the `delete-step/accepts` before document (one saw machine, 1 m stock, `step-1` consuming `stock`, same child
ids as the sibling JSON), `delete-step/accepts/snapshot/before/dsl.semio`. Delete-step offers only a text input (already proven by
other leaves), its inverse re-creates the step, so withdrawing the delete makes the re-create a duplicate id: a blocked review the
law resolves, restores and finalizes on the first case tried, in seconds, instead of burning the 512 MiB caller stock.

## Results
- With the create-step DSL: `conflict_history_edits_end_to_end` ok (log `generated/conflict/final.log`); `history_edits_end_to_end` FAILED (boolean gap) -> reverted.
- With the delete-step DSL: re-verification (`unit_tests::quick::` incl. both sweeps) was queued behind host memory pressure
  (foreign processes held about 7 GB, `repo capacity` refused with memoryUnreachable repeatedly); retry loop script `generated/conflict/retry.sh`, log `generated/conflict/final4.log`.
  `closes_mid_reserved_commit` was not run.

## Verified (2026-12-12)

The coordinator ran the converged tree with the final `delete-step` DSL fixture: `unit_tests::quick::conflict_history_edits_end_to_end` and `unit_tests::quick::history_edits_end_to_end` both passed (2 passed, 0 failed, 277 s).
