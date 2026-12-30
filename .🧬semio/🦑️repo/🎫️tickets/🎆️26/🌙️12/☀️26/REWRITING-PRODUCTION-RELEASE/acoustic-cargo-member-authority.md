# Acoustic Cargo member authority

The active publisher failed preparing the Hub acoustic component because its direct path dependency semio-acoustic-simulation had no authored workspace-member authority. The simulation Cargo manifest declares workspace = ../../../.., resolving to ✏️s/🔌️plugins/🔊️acoustic/Cargo.toml, which was absent; the parent s workspace excludes plugin trees. There is one Cargo package under acoustic.

Authenticated fleet reads g1-m02, g1-m16 and g1-m17 (20261230T074450486Z-35129-19l99q, 20261230T074449982Z-35130-pwga4j, 20261230T074449983Z-35131-qfyoj1) all report that root missing and the same simulation manifest SHA-256 a9d6ef5457a3b494592ac5a8c6f5680bf981a2f5a7a0461b153292ca1487caaf. No peer-authored root was available among them. Sibling Norm uses resolver 2 with explicit workspace members. The simulation package inherits no workspace fields.

The independent tomllib path and membership check acoustic-member-check.py failed on the missing root in 20261230T074513975Z-38705-kx227y. The root was created exclusively, with resolver 2 and its one actual package member, in 20261230T074518215Z-39256-jgjek7; the check passed in 20261230T074521321Z-39812-z1andv. Cargo locate-project --workspace independently returned the new root in 20261230T074529382Z-40789-674ppx. No lockfile or compiler was touched.
