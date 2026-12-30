# Periodic BRep collapsed edges and sphere payload

The existing domain `topology.cjs` already accepts collapsed edges only after strict sphere pole, curve, pcurve and ownership checks. Its TypeScript declaration now reflects the existing optional collapsed tag. The v2 linework decoder excludes these non-drawable edges after that validation, without shifting the original topology indexes used for seam marking. Cone fixture edges remain drawable.

The decoder calls the separately owned `recognizeSphere` and exposes `sphere?: CertifiedSphere` only on certified v2 input; its repeated, opposite-oriented same-face seam is marked. Authored v1 wire can carry a boolean seam annotation but the decoder projects it away, preserving the visible edge; v1 root certified sphere metadata is rejected. A direct zero-direction wire remains invalid.

Combined real decoder/cylinder/sphere tests passed 6/6 in `20261230T080309714Z-27409-vrqtmu`, including Three.js sphere comparison owned by the sphere recognizer. Scoped BRep TypeScript passed `20261230T080334928Z-37957-6bjtsg`. The broader periodic test remained red before sphere fit landed (`20261230T080207126Z-96875-05kuyf`): cone and torus certification and analytic bounds are separate owners and are not claimed here.
