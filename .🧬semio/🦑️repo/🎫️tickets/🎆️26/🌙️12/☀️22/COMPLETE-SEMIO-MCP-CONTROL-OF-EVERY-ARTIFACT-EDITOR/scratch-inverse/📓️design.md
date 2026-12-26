# Derived inverses beside the edit — design (not implemented)

Goal: the record keeps the inverse as written; recalculated inverses are derived data; every load recalculates them.

## Where inverses are overwritten today
- `🚪️io/📝️text` `adopt_loaded_replay` (native open), `take_report_replay` (live reprojection), hydration `AdoptInverse`.
- The guest store replacement (`🏗️initialization/🔁️replay/🧬️native`) computes each inverse and retires it: it adopts nothing.

## Smallest representation
`edit.inverse` stays the current (derived) one, so undo is unchanged. What must be added is the written one, only where it
differs: `EditMessages` (the per-edit ledger beside the envelope, 16 construction sites; `Edit` has 41) gets
`written_inverse: Option<Vec<encoded operation>>`. Bytes, not typed rows, so no new generic ownership.
- every overwrite site records the old inverse there first if nothing is recorded yet;
- `replace_edit_messages` and reprojection must carry it over (today they replace the whole row);
- print (`history_edit_from_edit`) writes it when present; parse starts without it, the load's replay records it again;
- the head writer already writes no head while a supersession exists.

## Guest replacement (the risky part)
The native fold must move the computed rows into `edit.inverse` (recording the written bytes) before it retires the
derived operation, under the same grant accounting; needs its own turn-bounded sub-phase and a law at 1 item per turn.

## Law
`📏️derived-inverse-law.rs` beside this note (store level, native). The guest path needs its own law through
`load_published_documents`.
