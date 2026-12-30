# 🔑️ 98: find tree rows by their key

Apply `98-row-key.patch` before `99-journeys.patch` (`patch -p1`). The live tree is unchanged.

## Matrix target syntax

A `Target` has a new field `rowKey`: the authored key of a row, compared whole with the row's `data-ui-node-key`. It is not localized and does not match the element `id`.

```json
{"role": "treeitem", "rowKey": "procedural-play-catalogue.neuron.brep.prim3d.box"}
```

A catalogue pick that also checks the visible name in the run's language clicks the row's label button inside the row:

```json
{"do": "click", "target": {"role": "button", "name": "g3d-terms:catalogue_brep_prim3d_box", "within": {"role": "treeitem", "rowKey": "procedural-play-catalogue.neuron.brep.prim3d.box"}}}
```

Only an activatable leaf row has a label button. Open a group with `{"do": "press", "target": {"role": "treeitem", "rowKey": "…"}, "key": "ArrowRight"}`; require a row gone with `{"do": "expect", …, "state": {"count": 0}}`.

`rowKey` may stand alone or together with `id`, `name`, `pattern`, `within`, `nth`. Allowed: 1–256 characters, no control characters, no leading or trailing space.

## Row key format

| Row | Key | Example |
|---|---|---|
| Catalogue operator | `procedural-play-catalogue.neuron.<operator id>` | `procedural-play-catalogue.neuron.brep.prim3d.box` |
| Catalogue export format | `procedural-play-catalogue.outputExport.<format>` | `procedural-play-catalogue.outputExport.obj` |
| Catalogue output action | `procedural-play-catalogue.outputAction.<action>` | `procedural-play-catalogue.outputAction.log` |
| Catalogue other widget | `procedural-play-catalogue.<kind>` | `procedural-play-catalogue.inputSlider` |
| Catalogue group | `procedural-play-catalogue.<section id>` | `procedural-play-catalogue.brep/Primitives 3D` |
| Document node | `n:<widget id>` | `n:size` |

The catalogue keys come from `📌️panels/🛍️catalogue/🪪️identity/🦀️.rs` and `group_id`; they already carried the operator id, so no Rust change was needed.

## What changed

- `🌳️Tree`: `TreeItem` and `SortableTreeItem` take `nodeKey` and write `data-ui-node-key` on every `role="treeitem"` variant; the data tree passes `item.windowKey`, which the interpreter already sets to the node key. Fixture `🧪️tests/🧫️fixtures/🔑️row-keys/🔣️.json` and component tests.
- `🧪️testing/♿️accessible`: `rowKey` in the target and resolver; vectors with testing-library as oracle.
- `🧪️testing/🧮️matrix`: schema, type, localization, Playwright locator, tests.
- The os journey law needed no change: it forbids only selector, css, xpath and testId spellings.

## Checks

- Both patches apply in order to copies of the live files; the result equals the edited trees.
- TypeScript compiler over the 14 changed `.ts`/`.tsx` files of both patches (scratch overlay on the live workspace): no errors in them.
- Node: Ajv and `parseMatrixV1` agree on the generation3d matrix and on accepted and refused row keys; Ajv admits the workflow expectations; 43 locator queries in jsdom return the expected ids.
- The journey selection Python oracle on a scratch mirror reports no disagreement.
- Not run: `bun`/`vitest` suites (matrix, accessible, Tree component, workflows, journey law) and every browser journey.
