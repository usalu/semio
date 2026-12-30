# 📦 AC1018 object-frame foundation

Added an isolated R2004 frame writer for a BS type, RL bit offset to the handle stream, encoded identity, caller-supplied inline data and handle bits, terminal one-bit padding, MS payload size and CRC-16. The caller supplies the inline object body, including any codepage-encoded strings; this slice does not yet encode those strings or complete any DWG section. It is not connected to the whole-file writer and the foreign-version save guard remains in force.

The language-neutral r2004-frame.json fixture contains two independent bit-level cases, including non-byte-aligned data and a multi-byte type. The separate r2004-frame-oracle.cjs generator produced the expected bytes and CRC. A Rust regression compares those bytes, opens each frame with the existing R2004 reader, checks both bit streams and checks CRC corruption rejection.

Focused repo test-rust request g49:72 remains pending. No native test result, independent full-file decode, or AC1018 document writer is claimed.
