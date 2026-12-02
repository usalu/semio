# Generic Borrowed XML Patch View

The XML diff module exports `XmlPatchView` and `XmlPatchNode`. Construction validates sparse coordinates, rejects unsupported multi-insert/removal and text-diff forms, and stages only changed element headers using XML's own attribute validation and apply functions. Child traversal borrows the base or replacement subtree; edited headers expose their child count separately from their intentionally empty embedded child vector. Distinct modified coordinates may be authored in any order.

Registered XML tests cover a narrow successor attribute removal and changed namespace declaration/name, borrowed descendant pointer identity, all 16 single insertion/removal position combinations, unsorted modifications, invalid attributes, duplicate targets, unsupported forms, and root replacement. An isolated Rust harness passed all three tests with the exact production view and XML attribute functions, but a stub XML model and independent child materializer. The full XML crate test remains outstanding; no managed Cargo build was started.

Construction and header staging are synchronous and may allocate and validate in proportion to patch and attribute size; they do not supply a retained funded preparation protocol.
