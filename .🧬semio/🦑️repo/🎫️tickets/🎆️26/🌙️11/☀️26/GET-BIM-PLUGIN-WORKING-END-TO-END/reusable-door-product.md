# Reusable Door Product

The private `reusable-door-product` stage uses the existing paired-solid shape and authenticated opening-relative fill placement, checks the completed typed opening and void, and emits an original `IFCDOOR` and `IFCRELFILLSELEMENT`. Its source method binds the opening to the selected door type and supplies effective instance dimensions and authored leaves and swing. The retained `IfcCompletedDoorFill` allows same-writer continuation. The separate `reusable-door-predecessor` stage adds its next-opening variant with ordinal continuity.

The first ground door is `o-g-cellar-door`, type `dr-int-90`: historical product #1171, fill #1172, opening #1154, void #1155 and host wall #722. Placement #1156 reuses axis #937; frame and leaf solids #1164 and #1168 feed shape #1169 and definition #1170. `run-ground-door-product.mjs` passed against both SHA-pinned retained IFCs via IfcOpenShell, rejecting changed operation, GUID, tag, height and fill endpoint.

Rustfmt parsed all staged files; no Rust build or integrated execution was run. Product manifest `bb4c961c7edb221b0290c92db26b9f11f131017489bfbca802700a0f14aef0e6`; predecessor manifest `22ad9f5cd05bf7842d87f7f1f000880bfeb07053ee6c4179e4b4666e589196ed`; base inventory `7eb97613f512dd6bc9f16a39e58b1afb85d39610d6d319ffe42565b65e481e91`.
