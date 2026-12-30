# Typed STEP edge-sense refusal

The typed Semio BRep edge lacks the STEP `EDGE_CURVE.same_sense` field, so the AP214 adapter now accepts only `.T.` and refuses `.F.`, unknown and missing senses before creating an edge. This explicitly narrows the existing lossy converter; it does not claim that every `.T.` curve has exact STEP fidelity. Supporting `.F.` requires a typed sense and exact trim/periodic/pcurve representation, not a coedge flip.

The language-neutral `edge-sense.json` records four admission cases. Its shape and expected outcomes passed an independent AJV check in `20261230T073528045Z-96733-wqqjc1`. Existing independent Three.js periodic arc midpoint oracle passed `20261230T073453264Z-88340-pa2bux`, demonstrating why opposite senses differ. A real adapter unit test covers those four inputs but was not run because no heavy Cargo was launched. There is no mounted native STEP ingress in this change.
