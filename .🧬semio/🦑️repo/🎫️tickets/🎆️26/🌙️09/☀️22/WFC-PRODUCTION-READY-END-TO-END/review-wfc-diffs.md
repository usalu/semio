# 🔎 WFC Plugin Diff Review

Scope: uncommitted changes under `✏️s/🔌️plugins/🀄️wfc/` (220 tracked files changed, 142 untracked files, about 6,300 added lines). Read-only review against `CLAUDE.md`. Paths below are relative to `✏️s/🔌️plugins/🀄️wfc/` unless stated otherwise. Artifact folders: `🗿️artifacts/🖼️bitmap`, `🔲️grid2d`, `◻️2d`, `🧱️grid3d`, `🧊️3d`, and `⚙️engine`.

Method: parsed the full diff into per-line added records with file and new line number. Ran targeted checks for panics, comments, debug output, docstrings, i18n, CRUD-style operations, legacy terms, schema/enum consistency, inverses and fixtures. Manually read the new 2d mutations, the bitmap retained mutation state machine, and the engine job-queue choice path. The code was not compiled or executed.

## Ranked findings

### High

1. **Panic on a user-driven path in the bitmap retained state machine.** `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🦀️.rs` lines 145, 149 to 151, 169 to 170, 374 to 378, 383 and 384 call `self.diff.as_ref().unwrap()`, `self.messages.as_mut().unwrap()`, `self.bytes.as_mut().unwrap()` and `self.cell_rows.as_ref().unwrap()`. The `self.bytes.take().unwrap()` in `scan_assignment` also falls in this group. These are reached from user mutations. Any phase or ordering slip panics instead of returning a `ValueError`. Lines 74 and 75 show the file already uses `ok_or_else(invalid)` elsewhere, so this is inconsistent.

2. **Same class of panic in the bitmap diff retained module.** `🖼️bitmap/🧬️schema/🔺️diff/🧳️retained.rs` lines 147, 148 and 173 call `self.candidate.as_ref().unwrap()`. Line 74 of the same file uses `ok_or_else(invalid)?` for the same field.

3. **Engine panic on an empty domain during the solve.** `⚙️engine/💼️job/🔁️job-queues-patterns-and-initialize/🦀️.rs:251` is `cursor.last_positive.or_else(|| self.state.domains[node.index()].first_set()).expect("unresolved domain")`. A contradictory authored document can reach this fallback. The fallback should return a job fault, not panic.

4. **Whole-document replace, not a mutation (CRUD-style).** `🖼️bitmap/✏️editor/🎮️commands/🎬️set-active-example/🦀️.rs` line 103 emits `Emit::effect(load_document_effect(&next))`. Lines 43 to 47 define `load_document_effect` as `Effect::LoadDocument { pack, spr }`, which replaces the whole document and writes no mutation row. This violates the "no CRUD, use mutations" rule. The grid2d and grid3d counterparts use `example_load_mutations` instead, so the bitmap artifact is inconsistent with its siblings.

5. **Leftover debug output in engine tests.** `⚙️engine/💼️job/🧪️tests/🔬️unit/🦀️.rs` lines 809, 822, 841 and 843 call `eprintln!` with `PROBE-ADM`, `PROBE-FUEL` and `wfc-job-throughput`. `⚙️engine/💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs` line 201 calls `eprintln!("PROBE-PUB ...")`. These are probe leftovers and must be removed or turned into assertions.

### Medium

6. **English-only user-facing diagnostics, no de counterpart.** Many new diff builders pass plain English `format!` or literal strings as `MutationOutcome` or `MutationMessage` text. Examples:
   - `🗿️artifacts/◻️2d/.../📛️change-tile-label/🔺️diff/🦀️.rs` lines 7 and 10 ("Tile ... does not exist", "may not carry a blank label").
   - `.../🔀️change-rule/🔺️diff/🦀️.rs` ("Rule ... references unknown tile", "already has these fields").
   - `.../🧷️change-edge-relation/🔺️diff/🦀️.rs` ("Edge ... needs a non-blank relation", "already has that relation").
   - `🗿️artifacts/◻️2d/.../✋️drag-slots/🔺️diff/🦀️.rs` ("a drag names at least one slot...", "a zero offset moves nothing").
   - `🗿️artifacts/🧱️grid3d/.../📐️resize-grid/🔺️diff/🦀️.rs` ("A grid axis cannot be empty.", "The grid is already ...").
   - `🗿️artifacts/🧱️grid3d/.../🔁️change-periodicity/🔺️diff/🦀️.rs` ("The grid already carries this periodicity.").
   - `🗿️artifacts/🖼️bitmap/🧬️schema/🧬️mutations/🧳️retained/🦀️.rs` lines 136 to 145 (`write!` English no-op and cascade messages).

   Only the `LocalizedLabel::native(en, de)` labels are bilingual. The pattern matches existing HEAD code, but the rule still applies to new code.

7. **Docstrings without a leading emoji.** New `///` or `//!` blocks in these files start without an emoji. Examples: `◻️2d/.../🕸️graph-view-args-and-gestures/🦀️.rs:97`; `.../🧭️dispatch-and-artifact-editor/🦀️.rs:153` to 155; `.../🧾️command-enum-and-retained-routes/🦀️.rs:206`; `🔲️grid2d/.../🪣fill/🦀️.rs:4`; `🔲️grid2d/.../🔲️grid/🦀️.rs:265`; `🖼️bitmap/.../🎬️set-active-example/🦀️.rs:6` to 10, 52, 53 and 95; `🖼️bitmap/.../📝️artifact-editor/🦀️.rs:404`; `🧊️3d/.../🕸️graph/🦀️.rs:4`; `🧱️grid3d/.../✏️editor/🦀️.rs:479`. Continuation lines were checked and are mostly fine.

8. **Dense one-line code.** `🖼️bitmap/.../🧳️retained/🦀️.rs` is about 413 lines, many with several statements and match arms per line (for example lines 131 to 151 and 374 to 384). This is hard to review and conflicts with the "concise code" rule. This may hide the bugs in items 1 and 2.

9. **Unnecessary IIFE in inverses.** `◻️2d/.../🎯️set-slot-positions/↩️inverse/🦀️.rs` and `.../✋️drag-slots/↩️inverse/🦀️.rs` wrap the body in `Ok((|| { ... })())`. Style only, but it also obscures the error path.

10. **Under-validated edge relation.** `🗿️artifacts/◻️2d/.../🧷️change-edge-relation/🔺️diff/🦀️.rs` accepts any non-blank relation string. Other relation fields in the same artifact accept free text too, so this is consistent but may be too loose.

### Low

11. **Empty region marker.** `🗿️artifacts/🔲️grid2d/.../🧬️mutations/🦀️.rs` contains an empty `//#region 🌉️TestBridge` block. Harmless, but dead.

12. **Expect on an unbounded iterator.** `◻️2d/.../🕸️graph-view-args-and-gestures/🦀️.rs:93` calls `.expect("an unbounded counter ...")`. An unbounded counter cannot fail in practice, so this is low risk.

13. **Single-line `if` with unwrap in test helpers.** Several bitmap test helpers unwrap fixture JSON, for example `🧪️tests/🔬️unit/🦀️.rs` and `🧪️tests/📖️contract/🦀️.rs`. This is acceptable in tests but the rule says tests should avoid unwrap on fixture input too.

## Checks that passed

- **Comments in bodies.** No plain `//` comment was added inside a function body. The only added `//#region` and `//#endregion` markers are structural and sit outside function bodies (`🖼️bitmap/.../📝️artifact-editor/` and `🧱️grid3d/🧬️schema/📸️snapshot/🦀️.rs:338`).
- **Schema versus enum.** For all five artifacts, the `oneOf` entries in `🧬️mutations/🔣️.json` match the Rust `Mutation` enum variants and the `KINDS` list one to one. Counts: bitmap 13, grid2d 16, 2d 20, grid3d 17, 3d 20.
- **Fixtures and inverses.** Each new 2d mutation (`change-tile-label`, `change-rule`, `change-edge-relation`) has an `↩️inverse`, a `🔺️diff`, a schema, and a fixture under `🧪️tests/🧫️fixtures/🧬️mutations/`. The inverses restore the base fields, and the no-op path in each diff is consistent.
- **Dependencies.** `Cargo.lock` changes list only internal crates. No external runtime dependency was added.
- **Legacy and compat terms.** No `legacy`, `compat`, `deprecated` or `shim` terms were added. The `original` names (`decode_original_fill`, `🛬️original/`) are existing wire-format names, not compatibility layers, but they are worth a rename review.
- **Console output.** No `console.log` was added to TypeScript.
- **Bitmap index math.** In `scan_pixel` (`🧳️retained/🦀️.rs:170`), `v.x + i as u32 % v.width` and `v.y + i as u32 / v.width` are correct. Division by zero is guarded by the `width == 0` check at line 74.
- **`ordered_index`.** It returns the first position whose key is greater than `id`, which is the correct insertion index for ascending ids.

## Suggested fix order

Items 1 to 5 first, then the i18n gaps in item 6, then the docstring and density items 7 to 10.
