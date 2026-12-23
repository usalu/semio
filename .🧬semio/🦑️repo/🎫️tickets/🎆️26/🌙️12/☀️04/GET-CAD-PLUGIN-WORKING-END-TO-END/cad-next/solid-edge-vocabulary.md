# Fillet and chamfer of solid edges: vocabulary (addition to `interaction-richness-contract.md`)

Principle: near a corner every point of a blend moves in proportion to its size. One analysis per pick gives the largest size and the outline as `base + rate * size`; a pointer move then needs no kernel, and the drawn outline is exactly the set of new edges of the result.

## Selection records
A picked vertex, edge or face carries `owner` (id of its object) and `ownerKind` (`solid`, `face`, `wire`). A straight picked edge also carries `length`.

## Effect
`{"mutation":"scene.edgeBlend","selection":E,"shape":"fillet"|"chamfer","assignTo":T}` analyses the picked edges of one solid. A picked flat face without openings stands for the edges around it. It assigns
- on success `{"object","edges":[picked ids],"count","length","outward","inward","largest","grip":{"origin","direction","perSize"}}`: `count` blended edges, `length` their total length, `outward`/`inward` how many turn each way, `largest` the largest radius or distance; `grip` is the middle of the last picked edge (for a face: of its edge whose middle is greatest by x, then y, then z), the unit direction into that one of its two faces that runs more level (equally level: the direction greatest by x, then y, then z), and how far the new border moves along it per unit of size. No runtime's own numbering decides.
- on refusal `{"object" (or null),"edges","refused":code,"reason":{"en","de"}}`.
- `null` when `selection` is no list or empty.

Codes: `pick-solid-edges` (a target is no edge or flat face of a solid), `edges-one-solid`, `edge-gone`, `edge-curved`, `face-curved`, `faces-flat`, `corner-mixed`, `corner-unequal`, `corner-skewed`, `corner-crowded`; at the commit also `no-edges`, `corner-size`, `radius-too-large`.

## Display item
`{"kind":"blend-outline","id","role","selection":E,"shape":"fillet"|"chamfer","size":E,"tone":E?}`: the new edges a blend of this size creates. Hidden without a valid blend, for a size that is no number > 0, and beyond `largest`.
Display value: `{"kind":"blend-outline","id","role","lines":[[point,…],…],"tone"?}`; the viewport draws each line as segments.

## Localized values
A `plain` value may be `{"en":text,"de":text}`; it is shown in the reader's language, in readout rows and label `values`.

## Back
`undo.pick` in a picking state also forgets the operands picked in that state.

## Commit actions (exact parameter names)
| Action | Parameters |
|---|---|
| `edit.fillet` | `edges`, `radius` (> 0) |
| `edit.chamfer` | `edges`, `distance` (> 0) |
`edges` are records or ids. All of them edges (or flat faces) of one solid: the solid is replaced under its own id, with its placement and attributes. Exactly two, at least one of them a curve: the corner of two curves, as before. The result kinds `fillet` and `chamfer` of `command.finish` are removed.

## Fixtures
- Kernel: `📐️brep/🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges` (`🐍️oracle.py` writes `🔣️.json`; `🔮️opencascade.mjs` reproduces it, 47 of 47).
- Session: `🎬️interaction-spec/🧪️tests/🧫️fixtures/🎨️edge-blends` picks edges by a point on them (`{"object","at"}`), so no runtime depends on another one's edge numbers.
