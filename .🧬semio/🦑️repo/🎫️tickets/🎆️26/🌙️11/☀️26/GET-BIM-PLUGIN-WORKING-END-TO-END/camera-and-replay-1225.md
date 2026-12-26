# Camera after orthographic → perspective, and the replay test for a held receiving remainder (2026-12-25)

## 1. Perspective camera inside the house

### Cause (read, not reproduced in a browser)
The two camera families give `zoom` different units. A parallel zoom is pixels per world unit (28 for the house), a perspective zoom is a lens factor (1).

- `♾️infinite/🌍️world/🎨️r3f/📐️projection/🔄️projection-matrices/🟦️.ts`, `worldProjectionTransitionPose` (before, lines 75-98): only perspective → parallel converted the scale. Parallel → perspective kept the eye and passed the zoom on.
- `…/🧮️projection-pose/🟦️.ts:15` (`worldProjectionSnapZoom`): `orbitCameraZoomForProjection("perspective", zoom)` returns `zoom ?? 1`, so the parallel zoom became the lens factor.
- The snap driver writes it to the camera (`🧭️gizmo-viewport/🟦️.tsx`, `zoomable.zoom = anim.to.zoom`), so the view is magnified about 28 times. It looks like standing inside the house; the eye has not moved. No fit is involved.
- Two tests asserted the fault ("never moves the camera for an ortho→persp mode-only switch", `snapZoom(threePoint, 50, true) === 50`).

### Fix (TypeScript, in ccx and ccy)
- A switch between families with a viewport keeps the target and the visible height. Towards perspective the eye moves along its sight line to `worldProjectionMatchedPerspectiveDistance(fov, zoom, height)` at zoom 1. Towards parallel the zoom is the matched one times the lens zoom (now also when the orientation changes, and without needing a previous spec).
- `worldProjectionSnapZoom` never carries a parallel zoom into perspective (it gives 1 when no viewport is known).

### Law and oracle
- `🎨️r3f/🧫️fixtures/🔁️projection-switch.json` (4 cases) with `🔁️projection-switch.oracle.py` (vector algebra, no three.js; `--check`).
- Vitest cases in `🧪️tests/🧪️chunkkey/📐️projection-poses-and-matrices/🟦️.ts`; the two tests above are corrected.
- Ran: oracle `--check` 4 of 4 (ccx and ccy). `projection-switch-law-1225.mjs <tree>` (this folder; node, evaluates the source text of the pose functions) 4 cases, 0 failures in both trees.

## 2. Replay: held receiving remainder

### Arithmetic (`🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs`, `quote_mode`; `🧵️job/⏱️context/🛬️owned/🦀️.rs`)
`_quoted` calls `quote_with(exact = false)` with a floor of capacity and release only (`quote_floor`). With a held scope (`loaned`, not retiring):

1. `body_copy = held.copy - control.copy`.
2. `if !exact`: while native actions are live (`pending_actions`), `quantum.items` and `quantum.copy_bytes` are clamped to what is held; capacity and release too; work to `body_work`.
3. The clamped quantum passes every test (copy and items have no floor), and the function returns `running(existing)`: **no stock is taken from the turn**.

So a step that needs 3326 copy bytes over a remainder worth 3257 is offered 3257. It cannot run, consumes nothing, leaves the remainder as it was, and the next turn gets the same answer, however large the turn is.

With `_exact`, step 2 is skipped, `quantum.copy <= body_copy` is false, and the code goes on to top the scope up from fresh stock (`need = max(target, existing) - existing`), or waits.

Without pending actions there is a second, weaker shrink: the top-up path clamps items and copy to `fresh - setup + held - reserve × control`. A later, larger turn repairs that one.

### Test (ccy): `native_supersession_of_an_edited_history_tops_up_a_held_receiving_remainder`
In `🏪️store/🏗️initialization/🔁️replay/🧬️supersession/🧪️tests/🦀️.rs`, data in `../🔣️.json` `editedHistory` (24 transitions × 8 inputs, 3326-byte payloads, expected table). Every turn is first offered copy stock for exactly the step's demand plus one scope (`tight_turn`), so the scope it claims keeps no copy remainder beyond its control; if that turn yields, a normal quoted turn follows. Under `_quoted` a later larger step should be served the remainder for ever and `assert!(complete)` fail; under `_exact` it tops up.

**Not compiled, not run.** "Fails with `_quoted`, passes with `_exact`" is derived from the arithmetic, not observed. It depends on at least one step having live actions and a demand above the remainder; the step sizes were not measured. To confirm: run it, then run it once with `receive` in `🔁️replay/🧬️supersession/🦀️.rs:46` set back to `_quoted`.

### The other uses of `_quoted`
- **Pack receiving**, `🔌️plugin/👷️job/🛬️receiving/📥️pack/🦀️.rs:42`: same defect, **changed to `_exact` in ccy**. The branch is taken only when `pinned` (`self.units`), that is after `Pending`, so actions are live. The quote is that pending action's own demand (`🌱️value/🛬️decode/🧳️owned/🧳️original/🦀️.rs:28`). On a short grant `advance_once` returns `Pending{work:0}` (line 84), which keeps `units` pinned (pack line 45) and asks again with the same quote: nothing consumed, same clamp. Whether a held remainder below the demand occurs in practice was not measured. Not compiled.
- **Child operation unit**, `…/👶️child-operation-unit/🦀️.rs:122` (`admit_original_batch_receiving`): can be shrunk in form, not changed. The quote's copy is `max(demand, half the turn)` (line 24) and the demand is one owner header. A short grant returns `Ok(None)` without effect (`🏪️store/🧩️composition/📨️emission/🧳️receiving/🦀️.rs:45`). A lasting stall needs live actions of another owner on the same decoder and a remainder below that header; no such path was found, and none was ruled out.
- **Same file, line 76** (`receiver.take`, also `_quoted`): the same shape and the same judgement; not changed.

## Not run
No cargo, no build, no vitest (memory), no browser. The browser finding is therefore not re-checked.

## Changed files
Paths under `🧰️framework/`.

**ccx and ccy** (identical):
- `🔨️modules/♾️infinite/🌍️world/🎨️r3f/📐️projection/🔄️projection-matrices/🟦️.ts`
- `…/🎨️r3f/📐️projection/🧮️projection-pose/🟦️.ts`
- `…/🎨️r3f/🧪️tests/🧪️chunkkey/📐️projection-poses-and-matrices/🟦️.ts`
- `…/🎨️r3f/🧫️fixtures/🔁️projection-switch.json`, `🔁️projection-switch.oracle.py` (new)

**ccy only:**
- `🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🧬️supersession/🧪️tests/🦀️.rs`
- `…/🧬️supersession/🔣️.json`
- `🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🛬️receiving/📥️pack/🦀️.rs`

**Ticket folder:** `camera-and-replay-1225.md`, `projection-switch-law-1225.mjs` (new).
