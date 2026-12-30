# 🧭 AC1018 header mode bits

The R2004 mode segment directly follows the units prefix and consists of 21 unaligned B values: nine typed mode fields, one retained unknown bit, then eleven typed mode fields. The existing older-version Header reader establishes this order and the R2004 version gate. The standalone encoder accepts the unknown value explicitly and does not invent a default or integrate with the guarded full-file writer.

The language-neutral fixture r2004-header-modes.json includes a three-bit leading stream and 21 mode bits. A separately implemented bit reader decoded all 24 fixture bits and matched the JSON fields; the Rust test additionally checks the repository reader, exact bytes and that switching the unknown bit changes only its position. This is a bit-level oracle, not an independent DWG application test; third-party DWG parser verification is still needed. The focused Rust test request g61:28 was queued behind host capacity, so no passing native result is claimed here.

The decoded unknown bit is currently discarded by the older Header reader and has no schema field. Preserve it as version-specific source metadata before full lossless Header serialization. Remaining Header variables, section framing, independent full-file validation and end-to-end AC1018 support remain outstanding. The full-file guard remains intact.
