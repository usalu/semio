# Sphere cavity linkage

The live placed-cut and analytic section sources referenced missing multi-cavity generation and cavity section modules. The generator and its result type were recovered from identical g1-m02 and g1-m21 sources, leaving existing transverse and single-cavity implementations untouched. The enclosed-only section module was recovered from g1-m02, matching the live placed-cut contract; g1-m21 additionally requires mixed crossing support absent from the live caller.

Focused sphere cut, cavity and section tests passed, including neutral two-cavity geometry checked against Three.js and a section area check that preserves the hole. Runs: 20261230T164408778Z-94102-5gumt7, 20261230T164436451Z-95481-ctusbp, 20261230T164501351Z-96548-earx6n.

## Duplicate export correction

Shared replication introduced two byte-identical multi-cavity generator definitions. One was removed while preserving the mixed-cut and single-cavity functions. Focused cavity and section tests passed 8/8 (run 20261230T172502763Z-25645-9zrykg); the placed-cut module linked successfully (run 20261230T172513410Z-26710-8qyqz1).
