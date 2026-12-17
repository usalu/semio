# Countersink Bore Proof

The current frustum cut is fail-closed in placement validation and kernel replay. It does not claim that a drilled hole exists. A durable countersink operation must store its bore radius, outer radius, axial depth and pose separately from a generic Cut before it can be safely enabled.

For the first bounded supported case, replay the selected input piece and request `Brep::live_bore_preview(handle)`. Admit only an existing certified rectangular-stock bore whose `is_open(false)` and `is_open(true)` are both true, whose world XY center and radius match the intended bore, whose pose is aligned to the certified world-Z axis, and whose selected entry surface and intended axial depth agree with the certified span. A blind bore fails even if the entry end is open. An absent provenance, nonfinite value, rotated or unrecognized stock, ambiguous input, nonmatching axis, radius or entry face fails closed. Keep tolerances tied to the kernel tolerance and test just-inside and just-outside cases.

Use one shared proof before pointer ghost acceptance, command commit and replay. Preview and commit must resolve and replay the selected input rather than using the original stock or a last-step heuristic; replay must independently recheck the actual input handle. Persist the new tagged operation through schema, GraphQL, protobuf, TypeScript, text, Pack, both SQLite projections and semantic budgets. Tests need a real through-drilled stock followed by a concentric countersink, independent annular-volume oracle, virgin stock, blind bore, off-axis, radius mismatch, entry-face mismatch and archived replay. Existing general frustum shapes must not implicitly acquire countersink semantics once a distinct operation is introduced.

The current all-capability law must report countersinking as blocked until that operation and proof land.


## Native replay finding

The countersink guard is fail-closed and uses the shared preview cache. The native inference suite rejected the through-bore fixture: the synchronous Boolean path registers its output without the Bore provenance required by the guard, and synchronous transforms also discard primitive provenance. Consequently this path currently cannot certify a replayed through-bore. The native topology verifier `certify_bore_stock` can prove the complete one-wall, two-opening rectangular bore; its result must be cached on the replayed piece before the guard can admit it. The downstream frustum Boolean must also pass native replay before the operation is considered functional. The initial sync-cut provenance test has the same unverified assumption.

The current candidate uses the existing complete topology verifier once on each drill result, caches its bore geometry with that replayed piece, and checks the requested countersink against the cached certificate. Native tests are required to establish whether the synchronous Boolean result has the topology expected by the verifier and whether the subsequent frustum cut succeeds.

A dedicated `OpenBoreCertificate` now carries only the proven bounds, bore center and radius; the production replay computes it once for a drill result and caches it with that piece. The isolated native topology test is running in the managed repo lane; its captured snapshot precedes the certificate type cleanup.

The full native inference suite confirmed the through-bore proof succeeds, then the generic frustum Boolean failed closed-shell and pcurve validation. The current candidate replaces that coincident Boolean with a bounded analytic box/cylinder/cone boundary, stages funded publication and validates a private body before synchronous publication. This candidate and its measured volume remain unverified until the new native tests pass.

The bounded replacement passed the isolated native BRep test: complete shell/pcurve validation, annular volume comparison and rejection of virgin, blind, off-axis, wrong-radius and nonrectangular stock. The integrated inference suite also passed 29/29 including through-bore-to-countersink replay.
