# Editing and sourcing journey coverage (2026-11-28)

Scope: `journey-editing.ts`, `sourcing-journey.ts` (only helper-free edits; `journey-kit.ts` untouched). Run: `JOURNEY=editing|journey <bun> <file> en|de`, logs `🗑️generated/cov-edit-*.log`.

## Added assertions
- Row 152 keyboard clipboard: `ControlOrMeta+c/x/v` from the Pool row: copy changes nothing, cut uncurates, paste restores 3, second paste 6, uncurated Pool row copy+paste adds 1 and leaves the other kind untouched.
- Rows 49/52 hover: hovered Pool row and hovered Curated row paint a non-transparent background (computed style), all other rows and the other table stay plain, leaving clears it. Finding: hovering a Pool row does not change the Grid canvas (hash identical), so "hover broadcast" to the Grid is not a product behavior; the effect asserted is the hovered row itself.
- Marquee (rows 49/51) rewritten so merge modes are distinguishable from replace: right-half marquee gives IPE, left-half gives KVH, Shift adds (KVH+IPE), Ctrl subtracts (KVH). The old shift/ctrl steps were vacuous (replace gave the same result).
- Rows 61/154/155 window events: a mouse-held Grid marquee gesture is interrupted by a real pane blur (focus moves to a Pool row) and by a lost pointer capture without pointerup. Proof of trigger: capture listeners on the Grid pane count the blur and the extra lostpointercapture (the exact predicates of `windowHostEventHandlersV1`). Proof of "no trace": the count edit made before is undone and redone by exactly one ControlOrMeta+z / +Shift+z afterwards, no count changed, and the next marquee still selects. The hostEvent dispatch itself is in-process and not observable from the browser; sourcing implements no `host_event`, so there is no further program-side effect to assert.
- Row 67 geometry: with display "representative", the empty Grid, one beam (KVH), one slab (CLT) and one window (casement) give four distinct canvas hashes; removing each kind changes the canvas again.
- Row 143 drag hint (sourcing-journey): hovering the transfer handle shows exactly one tooltip "Drag to window" / "Verschieben", the handle's aria-label equals it, and the tooltip disappears when the pointer leaves.

## Vacuity fixes
- Single selection mode: Select All must select exactly Glulam (was `<= 1`), shift and ctrl click replace.
- Grid marquee hover "no fault" check removed (replaced by real hover step).
- sourcing-journey: `BAD` was used but not imported (ReferenceError waiting to happen), now imported; windows step checks exactly one tabpanel per window (was substring of body text); undo must return exactly "2" (was `!= "3"`); sort asserts `aria-sort` after both clicks; typology filter must be a strict subset of the total; Grid canvas step also requires a non-blank canvas (PNG > 20 kB).
- A clipboard step depended on state left by the new keyboard step; it now starts with `fresh()`.

## Findings (not fixed)
- Grid marquee with Shift+Ctrl resolves to additive, not invertive (`resolveWorldMergeMode` says invertive); tried Control/Meta/both, orders. Not asserted, root cause not traced.
- Unknown granularity gives no visible refusal; the step proves selection still works with `object`, it cannot prove the refusal itself.
- Select All in single mode logs a `console.error` "interaction selection lost reason=validate-state-pruned" for the expected pruning (noise, not in BAD).
- Escape with the Grid focused does not clear the selection (tables do); tests use clearSelection.

## Results
See the final section below. Runs on this host were disturbed by swapping: Chromium was killed mid-run twice and the program once stalled 36 s ("antwortet seit 36 s nicht"), which fails whichever step is running; those runs were repeated.

### Final passes
- sourcing-journey en 17/17, de 17/17 (`cov-edit-journey-{en,de}.log`).
- journey-editing en 24/24, de 24/24 (`cov-edit-editing-{en,de}.log`), after the load-disturbed runs were repeated.
- No product code changed, no wasm rebuild, no cargo run.
