# Rectangle Overlap Storage

The vocabulary rectangle sweep uses an indexed AVL arena and an expiry heap. Both allocations require explicit fallible admission, report copy, allocation and release effects, and are released independently on cancellation. Duplicate records are reported immediately; closed-edge intersection remains an overlap. Recording before admission returns `None`.

Standalone Rust tests passed for a deterministic brute-force intersection oracle, 10,000 disjoint rectangles in both simultaneous and expiring arrangements, closed edges, duplicate handling, and allocation admission and release. A managed build was not run for this isolated component.
