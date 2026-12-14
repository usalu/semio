# Original roof-wall axis drafts

The private `zik-roof-wall-axis-points`, `zil-open-axis-writer`, and `zim-roof-wall-axis-curve` stages prepare two axis point receipts and the ordered open polyline. Each endpoint comes from the original profile's axis, is source-bound to the same wall and opening proof, and uses the existing writer point-once path. The curve retains and rechecks the exact two writer-local IDs. The carrier must retain the writer and proof and establish its actual extrusion predecessor before publication.

Independently comparing the pinned House authored axes with the historical IFC rows gives north [(10,8),(0,8)] = [#498,#524] and south [(0,0),(10,0)] = [#468,#497]. The historical curves are #525 and #549. The existing language-neutral `ifc-house-roof-wall-extrusions.json` records the same IFC references; no IDs are hardcoded in the drafts.

Point-once lookup currently charges (shared.len + issued_points.len + 2) × 4096 work units atomically. It may exceed mounted live fuel; a resumable lookup is being developed separately. The three stages are uncompiled, untested and not mounted. The donor still needs a same-carrier test covering the historical sequence, reuse, wrong source, denial, controlled retirement and exact curve verification.

The `zir-axis-borrowed-receipt` successor shares work-only curve verification between the two accessors: `receipt_step` lends the receipt without spending a retained item, while `id_step` still admits its ID copy. The point and open-curve verifiers charge work only. This change is uncompiled and untested.
