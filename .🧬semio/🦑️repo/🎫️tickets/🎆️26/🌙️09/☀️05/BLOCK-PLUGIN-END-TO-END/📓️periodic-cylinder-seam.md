# Certified cylinder seam

The typed BRep decoder now marks the repeated cylinder side edge as `periodicSeam` only after the existing full cylinder recognizer certifies the solid and the two coedges have opposing directions. It takes the side face from the certified solid shell; authored edges stay in the payload. The neutral unit-cylinder fixture, invalid coedge and inconsistent pcurve tests passed `20261230T075931305Z-24113-q5j1ph` (red before implementation `20261230T075835296Z-96668-601nbt`).

The broader incoming periodic suite remains unsupported: the current decoder rejects sphere/cone collapsed zero-direction edges and has no certified sphere, cone or torus recognition, and corresponding analytic bounds depend on those payloads. Its pre-change run `20261230T075753319Z-77565-g6gu0c` failed 2/2. This cylinder increment does not certify or hide seams on those geometries; full suite remains a release blocker.
