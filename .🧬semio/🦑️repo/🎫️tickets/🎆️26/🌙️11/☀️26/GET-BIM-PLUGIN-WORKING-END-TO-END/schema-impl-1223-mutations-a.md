# 🧬️ Schema 1223: mutation leaves `mut-any-194`…`216` (part mutations-a)

Written in `~/.frz/features1223` only. **Not compiled, no test run.** `S` = `…/✳️any/🧬️schema`, `M` = `S/🧬️mutations`.

## Exists

- 23 leaves (tags 26000–26022): descriptor, root, `🦠️mutation`, `🔺️diff`, `↩️inverse` (the `🧬️schema/🔣️.json` files are the mirrors agent's, unchanged). EN and DE labels.
- 19 packages:

| Crate | Leaves |
| --- | --- |
| 194 | `pin-elements` + `unpin-elements` |
| 196, 197, 198 | `create-spot`, `set-spot`, `delete-spot` |
| 199, 200, 201 | `create-detail`, `set-detail`, `delete-detail` |
| 202, 203 | `create-view-template` + `delete-view-template`, `set-view-template` |
| 205, 206 | `create-view-filter` + `delete-view-filter`, `set-view-filter` |
| 208–212 | element, view category, view filter, template category, template filter override |
| 213, 214 | `create-line-style` + `delete-line-style`, `set-line-style` |
| 216 | `set-object-style` |

- Registry rows: workspace members, façade and aggregate (`mut-any-190`) manifests, `📜️script.ts`, `ModelMutation` (variants, `sync_bounded`, `leaves`), binary protocol, text grammar, both `KINDS` lists (267 each, equal to the variants; the mutate test also got 20 design-option, support and load kinds it already lacked before).
- Existing leaves: `set-view` (+`template`, `callout`; `top`, `bottom`, `section_box`, `scope_box` were added concurrently, duplicates removed), `set-site` (+`georeference`, checked), `set-material` (+two hatches, checked), `create-material` (hatch check), `set-viewport` (+`detail_number`), `set-project-info` (+7 fields, `Project::problem`), `set-stair` (+`winders`), `delete-annotation-style` (refused while a spot uses the style).
- `📍️placement::stair_issue` refuses impossible winders; `ramp-runs` now depends on `winders`, which became a workspace member.
- Fixtures 02, 04, 05, 06, 07, 08 (both), 09, 14, 24, 25 and also 18 (vertices; nobody's mutation) are in wire notation; `MoveElements.delta` → `vector`, `Removed` → `Deleted`. Fixture 20 already had `author`.

## Checked

`python3 -I schema-impl-1223-mutations-a-check.py`: 99 operations and 47 diffs of those fixtures pass the JSON mirrors (operations of `Invariant` refusals skipped); every Rust file changed since the Rust part parses with `rustfmt`.

## Deviations

- Mutually dependent create/delete and pin/unpin share one crate (as `set-`/`remove-component-override` does); numbers 195, 204, 207, 215 are unused.
- `pin`/`unpin` are not approved verbs of the framework: the semantics are `set pins` / `remove pins`, the kinds stay `pin-elements` / `unpin-elements`.
- Override leaves offer `restoring_row(row)`; `cascade-restore` builds the same rows by hand.

## Missing

- No per-leaf tests, fixtures, `🥒️.feature` rows or oracle entries for the 23 kinds: `mutate-model-1-any` will fail until they exist.
- `split-wall` (copy wall foundation, element overrides, keynote assignment) and `set-element-storey` (move foundations with their host) are untouched: they are not payload fields.
- Refusal messages are English only, as in the existing leaves; no `bim.pin.pinned` fault code.
- Crate size limits not measured (new crates are a few KB each; the aggregate and `ramp-runs` grew).
- `Cargo.lock` not updated.

## Scripts

`schema-impl-1223-mutations-a.py` (writes leaves and packages; overwrites), `…-registry.py` (idempotent rows), `…-check.py`. The fixture generator `schema-fixtures-1223.py` was changed in place (shared with the other part).
