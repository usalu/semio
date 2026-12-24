# No body lost: rules (2026-12-23)

S = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. Work in `~/.frz/bodies/{a,b}` on files of `~/.frz/bim`.

## 1. One cleaned region, used by everything
A single helper turns an authored outline and its openings into the region an element really covers. Every consumer (solid, plan, section, area, volume, energy, exports) takes the region from there; nobody triangulates or measures raw rings.
1. Curves flattened with the tolerance used today. Doubled points and points within 1e-6 m of their neighbour go. Direction does not matter.
2. An outline that crosses itself covers every place it winds around at least once (non-zero rule): a figure of eight keeps both lobes, a loop drawn twice stays filled. A spike without area disappears.
3. Openings follow the same rule each, then are united. The region is outline minus openings: what sticks out is cut off, overlapping and touching ones become one, one inside another adds nothing.
4. Pieces and gaps thinner than 1e-6 m do not count. The result is zero or more parts, each one outline with holes that neither touch nor cross. Each part gives a prism; the parts together are one body.
5. Clean input returns unchanged, point for point, so that nothing that is right today moves and no cached value changes.
For walls the same holds in the plane of the face, after joins and trims, for all cuts of a layer together. Profiles (columns, beams, railings, sweeps, mullions, families) follow 1, 2 and 4.

**Authored data is never changed.** Exports write what was authored; only derived geometry and numbers use the region.

## 2. Nothing vanishes silently
| Case | Finding | Body |
| --- | --- | --- |
| region equals the plain reading | none | body |
| changed by cleaning, area moved by more than 1e-4 m² | warning: what was cut off, united or resolved, and by how much | cleaned body |
| nothing left, or the kernel still gives no mesh | error: element, reason, what to do | stand-in |
The finding names the element (and the opening where one is the cause), is selectable from the diagnostics panel like the others, EN and DE. An element that has no body by its nature (no type, thickness zero, ...) keeps the message it has today; look for such cases without one.
The stand-in: the outline raised to the element's height, or its bounding box when there is no outline, drawn clearly as a stand-in (one new render state, not a new material), selectable in plan and 3D. It counts for picking, bounds and framing, **never** for volume, area, cost, energy, clash or IFC quantities; these show no number and refer to the finding. IFC and gbXML export write the element without a body and say so in the export notes.

## 3. All ways in
Edit rules stay as strict as they are (they refuse what a person can still correct). Import, opening a file, paste, families and remote edits reach the same helper, because it sits in the inference and not in the input.

## 4. Numbers
Volumes and areas against a second implementation (Shapely through the project's oracle environment, `~/Library/Caches/semio/staffage-oracles/geometry`): walls with 1 to 5 openings of every arrangement, slabs, ceilings, roofs, stairs; all elements of house, demo and office as fixed expected values (`w-g-north` 9.19 m³).
Works before and after the framework change, does not read `refusal`.
