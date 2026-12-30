# Typed STEP placement axis direction

STEP `DIRECTION` consists of ratios, not a length. The typed AP214 adapter now normalizes nonzero finite `AXIS2_PLACEMENT_3D.axis` ratios before storing plane normals and the supported curved primitive axes. An omitted `$` axis remains +Z; zero/nonfinite direction and malformed non-reference axes are refused. The line-vector magnitude conversion remains separate. `ref_direction` is still not represented and this change does not claim orientation fidelity for anisotropic primitives.

The language-neutral `axis-direction.json` lists scaled and oblique directions, zero refusal and the omitted default. Independent Three.js direction normalization passed its four cases (`20261230T075029236Z-15532-hktt0u`). Actual typed-adapter tests cover import, default and zero, and paired STEP serialization/reimport; they are source-ready but were not run because no heavy Cargo was launched.
