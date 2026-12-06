# History-edit issuer regression

## Symptom
Seven PDF history-edit acceptance tests faulted with `value.refusal` (`workLimit`): "original snapshot issuer tickets must close before accepting another source".

## Root cause
`TimeTravelStoreState::settle` (time-travel `store-state`) is called synchronously on every session stage change (history edit restore and finalize). It demanded custody for two snapshot slots unconditionally via `snapshot_custody_available(2)`, which refuses while any snapshot issuer ticket is still closing (`snapshot_issuer_close`). The retirement ladder starts closing the issuers as soon as the previous session left no snapshot alias and no preview base (`original_retirement_step`), so a new session starting while that teardown was still in flight was refused although `settle` had nothing to retire.

## Fix
`settle` now counts the snapshots it will actually retire (preview base outside Editing, preview outside Editing/Replaying, head when Inactive) and checks custody for exactly that count, skipping the check when it is zero.

## Files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🗄️store-state/🦀️.rs` (`settle`)

## Verification
- First run (`hie/run1.log`) still failed 6 of 16 with the same fault, but the cargo build had started before the `settle` edit reached the time-travel crate, so it exercised the old code.
- Rebuilt run with a temporary backtrace probe: `pdf14::history_edits_end_to_end` passed. Probe removed afterwards.
- `repo cargo ... -p semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests --lib history_edits_end_to_end`: 16 passed, 0 failed (all of pdf14, 14a, 14x, 17a, 17e, 17h, 17ua, 17x, plain and conflict).
- `repo cargo ... -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests --lib conflict_history_edits_end_to_end`: 1 passed.
- Not run: a separate neighbouring framework test of the issuer; the 17 snapshot-value and registered-edit tests cover the same path.
- The refusing call was never observed directly (the probe output is swallowed by passing tests); the attribution to `settle` rests on the tests turning green with only that change.
