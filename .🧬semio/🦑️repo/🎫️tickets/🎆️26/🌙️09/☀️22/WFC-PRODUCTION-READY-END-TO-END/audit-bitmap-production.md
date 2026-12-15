# WFC Bitmap Artifact: Production-Readiness Audit (read-only)

Scope: `s.wfc.bitmap@1`, read-only. No source files were edited and no git commands were run.
Runtime behaviour was not executed. Findings come from reading the code.

Path abbreviations used below:
- ART = `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap`
- STD = `ART/🏅️standards/🔖️1/🪆️subsets/✳️any`
- ED = `STD/✏️editor`
- SCH = `STD/🧬️schema`

## 1. Editability: document schema fields

Source: `SCH/📸️snapshot/🔣️.json` (document = `seed`, `input`, `output`, `model`, `pinned`).

| Schema field | Mutation(s) | Bridge (`ED/🎛️command-and-action-bridge/🦀️.rs`) | UI form | Status |
|---|---|---|---|---|
| `schema` (const) | none | none | none | Correct (not editable) |
| `seed` | `change-seed` | :224 | `ChangeSeed` stepper, group `solver` | Editable |
| `input.width`, `input.height` | `resize-input` | :225 | stepper | Editable |
| `input.pixels` | `set-input-pixels`, `paint-stroke` | :226, :246 | brush only; "Paint Pixels" needs raw base64 text (`ED/🪟️windows/🖼️input/🦀️.rs` ~:65) | Editable, poor UX |
| `input.palette[]` | `add-`, `change-`, `remove-palette-color` | :233-235 | steppers and sliders | Editable |
| `output.width`, `output.height`, `output.periodic` | `resize-output` | :236 | steppers and toggle | Editable |
| `model.patternSize`, `symmetry`, `periodicInput`, `ground` | `change-model` | :237-241 | stepper, stepper, toggle, stepper | Editable; `ground` silently ignored (see 2.9) |
| `pinned[]` | `pin-pixel`, `unpin-pixel`, `pin-solution` | :243-244 | x/y steppers only | Editable one cell at a time; no bulk clear; no canvas click |

Mutation without UI: `restore-pins` (`STD/🧬️schema/🧬️mutations/↩️restore-pins/🔣️.json` `"editable": false`). This is intentional.

## 2. Findings ranked by severity

### Blocker

**2.1 Silent destructive defaults on missing action arguments.**
`ED/🎛️command-and-action-bridge/🦀️.rs:224-243, 251`. Missing args fall back to values with side effects:
- `resize-input` (:225) without `width`/`height` resizes the sample to 16x16 and crops pixels.
- `remove-palette-color` (:235) and `add/change-palette-color` (:233-234) without `index` act on index 0.
- `change-model` (:241) without `ground` clears the ground.
- `change-seed` (:224) without `seed` sets seed 1.
- `set-input-pixels` (:226-232) without `width`/`height` defaults to 1x1.

Fix: make these args required and return `app.command.invalid` when absent. Remove every `*_or(..., fallback)` on mutating verbs.

**2.2 Example switch silently discards the document.**
`ED/🎮️commands/🎬️set-active-example/🦀️.rs:43-47, 56`. Switching examples emits `Effect::LoadDocument` with no history row and no confirmation. All edits, pins and history are dropped. The doc comment (lines 6-8) states this is intentional.

Fix: gate the load on a dirty check with confirmation, or make the load an undoable whole-document mutation.

### Major

**2.3 Pin-solution is a dead end.**
- No `clear-pins` / `unpin-all` mutation or command. Clearing requires up to 262,144 `unpin-pixel` edits. Grep for `clear.?pin|unpin.?all` finds nothing.
- Pinning all cells makes the seed a no-op. `ChangeSeed` has no effect, and nothing warns the user.
- Colours used by pins cannot be removed: `SCH/🧬️mutations/🧽️remove-palette-color/🔺️diff/🦀️.rs:14-15`.
- The inverse of `pin-solution` stores the whole previous pin list (`SCH/🧬️mutations/📌️pin-solution/🔺️diff/🦀️.rs:24`), so history grows by up to 262k rows per solve.

Fix: add a `clear-pins` mutation with its inverse, an output-window action, and a warning when a seed change has no effect on a fully pinned output.

**2.4 Mutation JSON schema is missing two real variants.**
`SCH/🧬️mutations/🔣️.json` `oneOf` lists 11 entries, ending at `PaintInputStroke` (~:130). Missing: `PinSolution` and `RestorePins`. Both exist in `SCH/🧬️mutations/🦀️.rs:29-30`. A persisted `pin-solution` mutation fails schema validation.

Fix: add both `oneOf` entries and a unit test that compares the `oneOf` keys with the enum variants.

**2.5 Quadratic pin resolution in the solver.**
`SCH/💡️inferences/🦀️.rs:160` runs `(0..pattern_count).find(...)` for every pin. Line 165 does the same for `ground`. Lines 169-172 call `fixed.iter().any(...)` for every cell of the ground row. A full 512x512 Pin Solution has 262,144 pins, so re-solving costs on the order of 10^9 operations.

Fix: precompute a colour-to-pattern table once (palette-sized). Track fixed nodes in a bitset.

**2.6 Output render rebuilds the whole layer scene on every frame.**
`ART/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🦀️.rs:40-58`. `bitmap_layers_json` regenerates the full `Vec<Value>` for block sizes 1, 2, 4, ... and serialises each attempt to test the 24 KB budget. At 512x512 with a noisy output, block 1 creates about 262k path objects, each with five segments. The memo at `ED/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:124-130` also clones the document, transient and config on every cache miss.

Fix: compute run-length runs once, or emit one raster layer. Count the budget instead of serialising to measure it.

**2.7 Interaction gaps: no direct pinning and missing input tools.**
- Output canvas is not clickable for pins. Output window actions are only `pin-preview` and `solve` (`ED/🎭️modes/✏️edit/🪟️windows/🧩️output/🦀️.rs:52-58`). `canvas_actions()` is wired only to the input window.
- The input window has only a brush stroke and `set-active-color` (`ED/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs:42-49`). There is no eraser, flood fill, rectangle or eyedropper. A grep for erase/eyedrop/flood/rectangle finds nothing.
- No keyboard shortcuts or keymap anywhere in ART or the hub composition (undo/redo, stroke cancel, fill pause/step). The framework has tool-run pause/resume/step actions (`🧰️framework/🔨️modules/⏯️tool-run/🕹️actions/🦀️.rs`), but the bitmap defines no bindings.

Fix: make output pixels clickable and add `pin-pixel` / `unpin-pixel` as pointer verbs on the output surface. Add flood-fill and eyedropper tools and a keymap.

**2.8 Non-localised messages.**
- 45 `MutationOutcome::fatal/error/warning/info` calls use English literals with no German. Examples: `SCH/🧬️mutations/📐️resize-input/🔺️diff/🦀️.rs:14,17,20` and `⚙️change-model/🔺️diff/🦀️.rs:9,12,16,21`.
- Solver errors are raw English codes returned as `Err("bitmap-inference-…")` (`SCH/💡️inferences/🦀️.rs:139-170`). None of these codes appear in `fault_notices` (`ED/📝️artifact-editor/🦀️.rs:12-35`).

Fix: route all messages through `LocalizedLabel::native(en, de)`. Add notices for every `bitmap-inference-*` code.

**2.9 Ground setting silently ignored.**
`SCH/💡️inferences/🦀️.rs:165-175`. If no pattern anchors the ground colour, `if let Some(pattern)` skips it without a warning. The user sets ground and gets no effect.

Fix: return a warning or fault when the ground colour has no pattern.

### Minor

**2.10 Test gaps for shrink and resize.** `SCH/🧬️mutations/📐️resize-input/🧪️tests/📐️grows/` covers grow only. There is no shrink fixture for input, no narrowing fixture for `change-model`, and no grow fixture for `resize-output`. The `resize-input` diff comment (`.../🔺️diff/🦀️.rs:3-7`) says the buffer is carried, but `writes` is empty (line 25).

**2.11 O(palette x pixels) and O(n) lookups.**
- `SCH/📸️snapshot/🦀️.rs:218-231` uses `Vec::contains` inside a pixel loop. A `[bool; 256]` would be enough.
- `indices()` at `:74-75` clones the entire pixel buffer on every call.
- `pin_index` (`:206-207`) and `ordered_pin_index` (`:213-214`) are linear scans used on every pin edit.

**2.12 Seed precision and clamping.** `ED/🎛️command-and-action-bridge/🦀️.rs:171-173, 219-224` reads numbers as `f64`. Seeds above 2^53 round silently. `u32_or` (:219) saturates negatives to 0 and huge values to `u32::MAX`. The seed schema has no maximum.

**2.13 Production `unwrap`/`expect` in the import route.** About 131 sites in production code. The import state machine `🔨️modules/🏠️host/💡️inferences/📥️route/🦀️.rs:199-398` unwraps `sources`, `pair` and `worker` on paths reached from untrusted imported bytes. Audit whether ordering can be violated by input.

**2.14 Scaffold placeholder.** `STD/🟦️.ts:1-3` is a `SCAFFOLD` stub, marked "not implemented". Anything importing the standard root TS gets only `SCAFFOLD = true`.

**2.15 Intentional ignored test.** `ART/🧪️tests/🔬️unit/🦀️.rs:233` `#[ignore]` on `emit_committed_fixtures`. This is a fixture generator that writes into the tree. It is by design, not a gap.

## 3. README promises

| Promise | Status (code-level) |
|---|---|
| Load bundled example | Implemented (`set-active-example`, 2 examples) |
| Paint the bitmap sample | Implemented (brush, `paint-stroke`) |
| Solve via fill tool with progress/pause/resume/step/cancel | Implemented in the framework, not verified at runtime |
| Preview; model/seed/pins are document content | Implemented (`transient` preview, `preview.stale` checks) |
| Pin Solution | Implemented (`pin-preview`, `pin-solution`); see 2.3 |
| Clearing selection restores initial example | Implemented (`set-active-example.rs:52`) |

No `todo!()`, `unimplemented!()`, or `FIXME` in bitmap production code. The only `TODO`-like marker is the scaffold in 2.14.

## 4. Priority order

1. 2.1 silent defaults (blocker)
2. 2.2 example switch data loss (blocker)
3. 2.4 schema drift
4. 2.5 quadratic pin resolution
5. 2.6 render cost
6. 2.3 pin-solution dead end
7. 2.7 pin on output, input tools, shortcuts
8. 2.8 localisation of messages
9. 2.9 ground silent
10. 2.10 tests
