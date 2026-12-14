# Original Upper Bathroom Wall Receivers

Private successor `🗑️generated/ifc-upper-bath-straight-receivers` has updates SHA-256 `7fbb3366dd7b0b391f60f1deb253daeae2216cbc4cee7a143caf317ea1e64087` and follows `ifc-ground-straight-inventory-receivers`. It admits ordinal 20 only after typed ordinal-19 material and ordinal 21 only after typed ordinal-20 material; ordinal 22 remains refused. Existing source-bound contour, storey, body, axis, shape and material paths are reused.

Both authored walls are centered Line/StoreyTop, st-upper, base offset zero, with no base slab. Bathroom South has one hosted opening; Bathroom East has none. Their historical placement parent is #492, depth is 2.7 and material usage is layer set #284 at 0.0725. Rust donor vectors include #813–815 and #823–825; selector tests cover the ordinal boundary.

Authored ordinals 23–29 also fit the same Line/StoreyTop/no-base-slab assumptions and have historical depth 2.7. They cannot be admitted until the typed material predecessor for curved Upper Bay ordinal 22 exists. Their source and historical vectors are in `ifc-upper-straight-inventory.vectors.json`; hosted openings are separate obligations. Scratch syntax passed; no compilation, runtime test or independent third-party fixture rerun was performed.
