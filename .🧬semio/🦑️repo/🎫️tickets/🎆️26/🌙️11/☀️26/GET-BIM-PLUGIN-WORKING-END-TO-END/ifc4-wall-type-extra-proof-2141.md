# IFC4 Wall Type Extra Proof

In the 2141 private overlay, `OriginalIfcWriterStart::wall_extra_set_step` builds three scalar rows, an extra set and a template link; `wall_type_step` puts the set into the matching wall type. The original ModelSnapshot implementation of `ifc_wall_extra_values` resolves the wall type key to the property map and requires exactly one Pset_WallCommon with three named typed values. The mutable `wall_functions` cursor retains the set ID only during type construction, so a later source-bound graph receipt or capture at issuance is required before that source set can be acknowledged by the occurrence cursor.

The same writer root has an earlier progress blocker: `append_layered_root_step` atomically requests 64 plus the lengths of the type key and name. Its callers have already paid an index-dependent work charge; its validation then compares complete strings and validates references before reserve/append. Lowering the charge or prepaying while still scanning the full values in one turn would not establish a 64-work guarantee. A sound change needs bytewise donor/source comparison with a stable source-bound certificate, fixed-metadata validation as a separate funded phase, and a final predecessor/graph check at append. This shared path has thirteen callers and cannot be changed safely without covering all supported root kinds.

The append authentication fix remains open. No Cargo or live source edit was performed.

The unmounted `OriginalLayeredRootTextProof` is staged as a possible bytewise comparison building block. It requires stable immutable source and donor buffers for its lifetime, and the owning writer must independently derive the supplied pairs from the authenticated source and frozen donor. It does not certify fixed fields, predecessor, or graph append, and no paid execution test was run.

## Retained receipt and census

The writer does retain `OriginalIfcWallReceipt.extra_link` by source index. A private proof now matches the pending type key bytewise, checks the complete type receipt inventory and same-graph wall type/set/template references, and authorizes acknowledgement of the exact source coordinates. The constant-memory chain handles its temporary type probe and only exposes a final checkpoint after cursor exhaustion. An IfcOpenShell oracle over both pinned captures confirmed wall type #272, set #271, and the three authored values.

The 2156 source fixture and editor handoff are staged with explicit forward and intermediate-retirement steps. Verifier run `20261213T220034781Z-10315-lqjcd2` checked parsing and overlay consistency; it did not compile or execute the fixture. The separate one-item commit arm addresses one grant conflict, while separately bounded keyed property-map access remains unresolved.
