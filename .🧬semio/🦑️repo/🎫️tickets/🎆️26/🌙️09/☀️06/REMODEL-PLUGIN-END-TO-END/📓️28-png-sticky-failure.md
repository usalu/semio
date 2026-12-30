# Texture-scaler terminal failure

The actual MeshTextureScaler now marks the in-flight phase Failed before each step and sets Done only after successful PNG/JPEG completion (or an already complete unchanged texture). Any decode, averaging, or encode error leaves the scaler in Failed; subsequent step calls return the same texture error rather than Ok(true) with incomplete bytes. Successful phase transitions and the output MIME are unchanged. MeshFileWork still maps this error to remodeling.mesh-file.texture.

The new language-neutral fixture contains an 8×4 PNG made by Python zlib plus the IDAT CRC offset and expected averaged RGBA samples. A separate Python stdlib oracle independently parses PNG chunks, validates CRCs, decompresses IDAT, checks the pixels and 4×2 averaged samples, and rejects the corrupted CRC; it passed. The registered Rust tests cover a CRC-corrupted PNG with repeated failed steps and valid completion parity.

A lightweight rustc harness compiled the actual scaler source with mocked decoder and encoder APIs. Before the fix it failed specifically because retry reported success after failure; after the fix it passed valid averaging/completion and repeated error/progress checks. This is a red/green check of the actual phase control, not a test of the real PNG decoder or full crate. The real Rust fixture tests and full native typecheck were not run while the compiler was reserved.

This safety invariant is not bounded PNG encoding, funded owner retirement, or an OBJ fix. Those remain as described in 📓️28-texture-png-encoder-plan.md.
