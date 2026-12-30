# Native portable catalog handoff

The native catalog helper validates the stored ZIP's EOCD, central and local headers, order, exact extents, descriptor, CRC and GLB framing before staging. It binds the original manifest's representation ordinals to the exact archive members for the Puzzle3D and Puzzle5D schemas. It stages each member through the existing native content-addressed byte-tree API, reports progress, supports cancellation and returns the original manifest with canonical roots.

Run `20261229T114601246Z-37353-ba0wcq` compiled the actual helper against cached first-party crates. It passed actual browser-writer and native descriptor archives, exact 1,440,388-byte GLB, Python ZIP oracle, both schema shapes, cancellation, progress and malformed archive/binding cases.

Run `20261229T114827299Z-46790-g2g18r` compiled the actual mounted picker, helper, staging and blob folder plus actual file-open chunk-envelope functions; only the document owner and operating-system chooser were stubbed. All 15 tests passed, including a real `.puzzle-catalog.zip` input, a 70 KiB raw manifest reassembled across multiple chunks with the same markers, exact byte-tree readback of the GLB and the ordinary legacy data-URL route. This verifies the picker handoff, not a fully mounted UI or document durability.
