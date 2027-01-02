# Simulation tree DOM source audit

Source audit only; no browser launch or generated DOM observation.

The interpreter `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx` maps authored item keys to `uiNodeDomId` and carries label and accessibility label into `TreeDataItem`. The stable ID owner `…/🪪️stable-dom-ids/🟦️.ts:23` emits `surface/key` for a keyed item. Thus the active slash-suffix selector in `acceptance/files.ts:161,169,177` matches the authored simulation IDs.

`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🟦️.tsx:587–595` renders the enclosing `role=tree`. `…/🪢️views/🟦️.tsx:83–138` gives each item its descriptor ID and label and recursively renders children. For the expandable status row, `…/🍃️item/🟦️.tsx:360–445` emits the ID and optional aria-label on the `role=treeitem` header, its label in `[data-slot=tree-label]`, and the open child content as a sibling of the header. Consequently the run row is not a DOM descendant of the status header: the helper’s `closest(role=tree)` fallback is necessary. It finds uniquely addressed sibling rows in that tree.

No definite mismatch between the present helper and this source was found. Reading the status header’s own `[data-slot=tree-label]` instead of its first nonempty text node would bind completion to the actual emitted label rather than incidental disclosure markup. A renderer fixture with one completed branch, unrelated completed branch, and changed status label would independently exercise scoping; actual browser markup and runtime visibility remain unverified here.
