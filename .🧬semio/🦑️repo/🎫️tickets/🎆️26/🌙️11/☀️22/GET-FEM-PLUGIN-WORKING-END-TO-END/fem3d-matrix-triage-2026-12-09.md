# 🔎️ FEM 3D and viewer3d Matrix FAIL Triage (2026-12-09)

Run: `h1209/3d` (81 PASS, 112 SLOW, 8 SKIP, 8 FAIL) and `h1209/viewer3d` (2 FAIL). Re-checks ran with `node run.mjs <app> --only <id>` into `🗑️generated/tri3d*` and `trivw*` after the main run ended.

| id | verdict | cause | fix | status |
|---|---|---|---|---|
| 3d.cam.orbit-middle | HARNESS (flake) | Passes in isolation (0 px left) and in the sequence wheel-zoom to orbit. In the full run the camera gesture started while a background re-solve and results redraw were still landing, so the "return" image differed. `gesture()` only waited for a stable hash. | `Ctx.gesture` waits for `solved(30000)` before the first snapshot (`lib.mjs`). Threshold (back <= 35 percent of forward) kept: a true reverse is 0 px. | fixed, verified (0 percent) |
| 3d.cam.orbit-left-transform | HARNESS | The start point was a fixed pixel (500,700). The window layout differs by run order (Model view 300-680 or 300-800), so the press landed on the First Floor slab (Transform selects it, highlight stays: 8122 px) or, after a first fix with another fixed point, in the Results window. | Start is derived from the live Model view box (`viewCenter`): 80 percent across, 15 percent down, drag `[-100,0]` (`checks-core.mjs`). | fixed, verified (0 px) |
| 3d.ckp.commit, create-alternative, switch-alternative | NOT TRIAGED (other agent) | Commit Checkpoint execute takes 30 s with no effect (observed commands 5 -> 23, history text changed, Checkout row not enabled). App-side stall. | none from here | skipped |
| 3d.inspect.select-cap | HARNESS precondition plus APP BUG | (1) House has 0 elements (`ELEMENTS (0)`), so the check had no row to test; also `"\b"` in a normal string was a backspace char. (2) With the precondition fixed, the check reaches the real U6 defect: the Node select of a support lists 24 of 63 nodes; node 55 "f5_7" is not selectable. | Harness: use the first Elements row, else the first Supports row (`Node` select), `\b` fixed; `entityIds` scrolls its header to the top first (`lib.mjs`). App: see below. | harness fixed; app bug open (check FAILs correctly) |
| 3d.edit.load-nodal-node | HARNESS | `editField` re-found the load row by `/@ n20_l1/`, but the edit changes that very text to `@ n00_g`, so the document re-read found "no tree row". | `editField` option `rowAfter(value)` re-finds the row by the new node (`lib.mjs`, `checks-model.mjs`). | fixed, verified (PASS, doc read "n00_g") |
| 3d.res.play-pause | HARNESS | The transport button is one toggle (`playing_toggle`, `📌️panels/📊️results/🦀️.rs:126`, label stays "Play", icon swaps). The check expected a separate "Pause" button, so it never paused (frozen=false). | Toggled state = aria-pressed/checked or the caption play mark; second click on the same toggle, then wait for stopped (`checks-results.mjs`). | fixed, verified (distinct 8, stopped, frozen); remaining SLOW is the 500 ms budget (effect 3388 ms) |
| viewer3d.viewer.wheel-zoom | HARNESS | The camera does return (full-page diff start vs reverse is only 1 px frame lines). The canvas focus outline at the clip edge matches the structure colour rule: thousands of extreme-x pixels, so n and rms moved (x1.31). | `analyze` ignores a 6 px margin of the clip (`lib.mjs`). | fixed, verified (x1.00 of start) |
| viewer3d.viewer.pan-and-left-orbit | HARNESS | Same focus outline polluted the centroid (40.7 px drift after dragging back). | Same margin fix. | fixed, verified (0.0 px; orbit 0 percent) |

## APP BUG: 3D reference selects capped at 24 options (inspection U6)

- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs:90` `SELECT_ITEMS_MAX = 24`, applied at line 191 (`options.into_iter().take(SELECT_ITEMS_MAX)`); same pattern for the Results Source select `📊️results/🦀️.rs:167` `RESULT_SOURCE_OPTIONS = 24` (line 180 `.take`).
- Root cause: `SelectProps.items` is `UiFixedList<SelectItem>` (`🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🧾️fields/🦀️.rs:15`), whose capacity is the `fixedListItems` budget (`📏️budget/🦀️.rs:18`, 32). The plugin truncates silently below that. House (63 nodes) loses 39 of them with no indicator.
- Proposed fix (Rust, needs wasm rebuild, not started): give selects their own capacity (`UiFixedList<SelectItem, UI_SELECT_ITEMS>`, budget `selectItems` at least 1024) and drop the `take` caps, or replace the node reference with a searchable picker. Keep a `+N` row as a fallback if the cap is ever hit. `3d.inspect.select-cap` and the Results Source case then pass without harness changes.

## Notes

- The viewer wheel direction check labels wheel up as "zoom out" (x0.88 spread) after the margin fix while the editor reads x1.09 zoom in; spread (rms) is not a monotonic zoom measure once geometry leaves the frame. The check only asserts change and return, so it stays strict on what matters.
- Probe: `matrix-v3/vw-zoom-probe.mjs` (wheel stream and spread over time).
