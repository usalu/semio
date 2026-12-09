# addBar Execute disabled right after addNode

## Cause (test harness, not product)
- The addBar form has four required fields: Start Node, End Node, Material, Section. The Execute button correctly stays `aria-disabled=true` while any is empty; its `-reason` element read "Section" in the probe once the other three were filled. This is the product validation working.
- `Ctx.refId("Sections")` returned `undefined`, so `performVerb` logged "arg ... has no value", skipped the Section field and left it empty. The resolved args in the failing run were only start, end and materialId.
- Why `undefined`: the Artifact tree is virtualized. `addNode` adds a row to NODES, which pushes the SECTIONS rows below the rendered window. The group header was expanded (`aria-expanded=true`) but 0 `... Section` rows were in the DOM, so both the id-keyed lookup and the text fallback came up empty.
- Without addNode (or with other checks in between, which move the scroll) the rows were still rendered.
- Also noted: `entityIds("Nodes")` only sees rendered rows, so Nodes index 0 is sometimes n1 and sometimes n2. That is harmless here.

## Fix
- `matrix-v3/lib.mjs` `Ctx.refId`: after `expandGroup`, if no row matches, call `findRow(re)`, which scrolls the tree until one is rendered.
- Probes (kept, inputs): `matrix-v3/ab-probe.mjs` (form field dump), `ab-sec.mjs`, `ab-sec2.mjs` (Sections lookup trace).

## Verification
`node run.mjs 2d --only act.addNode,act.addBar --out ../🗑️generated/addbar/r3`: addNode PASS, addBar PASS (effect after 1973 ms, args=[sectionId,materialId,end,start]).

## Product / rebuild
No product source changed. No wasm rebuild is needed.
