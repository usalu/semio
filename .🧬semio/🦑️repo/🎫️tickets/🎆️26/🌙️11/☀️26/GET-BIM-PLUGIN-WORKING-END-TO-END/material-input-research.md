# Deferred Material Input Captures

The House IFC contains one layer-set usage per wall at #4189–4218, followed by slab usages at #4219–4222 and ceiling usages at #4223–4226. Each relationship binds the emitted product to its immediately following usage; the warm GUID key uses the product tag.

The staged wall proof binds the writer-stamped wall product and its validated usage before carrier recycling. Slab and ceiling proofs retain the source-bound usage owner's nonce, ordinal, graph-issued product and layer-set identity. Their usage owners validate the original product and material at issuance. Each compact proof rechecks the graph when it lends a writer-private material binding.

These ticket-private donors passed rustfmt parsing. They have not been type-checked, fixture-run, or integrated into the material grouping receiver. Some wall and ceiling owners are recycled during issuance, so the corresponding compact proofs must be captured before recycling.

## Direct frame materials

House material relationship #4173 uses material #210 and begins with column type #343, beam type #350, column #1864 and beam #1872, followed by four other steel-associated products. The compact frame donor matches the occurrence's source type key and type material against the issued bootstrap and material inventories, then resolves the physical occurrence from the sealed containment inventory. Its two per-family bindings are exposed separately to preserve warm registration order. The donor covers the currently issued first column and first beam. It passed rustfmt parsing but has not been type-checked or fixture-run. IfcOpenShell independently verified the captured steel group and its first four classes and tags.

## Direct wall-sweep materials

House material relationship #4175 associates spruce material #234 with seven wall-sweep members, followed by roof and stair products. The private sweep capture uses the sealed source-scoped containment occurrence and matches the authored sweep material key against the issued material inventory one byte per turn. The seven products and complete group order passed the IfcOpenShell oracle `verify-house-sweep-material-bindings.py`. The donor passed rustfmt parsing but has not been type-checked or fixture-run. The warm export gives later runs a `:runN` registration key even though their IFC product tag remains the base sweep ID; the captured House group begins with run zero, so its relationship key uses the base tag.

## Contained-product coverage

The staged coverage owner checks one sealed containment/material pair per turn in both directions. It requires exactly one material binding for each selected wall, floor slab, ceiling, wall sweep, column, beam, ramp and railing parent, and checks that every selected-family binding names exactly one contained product. The reverse graph classifier excludes roof-layer slabs by requiring the FLOOR predefined type, and excludes non-sweep members by checking ObjectType. This check is intentionally conservative for sources with unresolved material references, which the warm emitter omits.

IfcOpenShell independently found 52 selected House products with one binding each. The oracle also exercised missing, duplicate and extra-member mutations. The private Rust donor passed rustfmt parsing but has not been type-checked or fixture-run.
