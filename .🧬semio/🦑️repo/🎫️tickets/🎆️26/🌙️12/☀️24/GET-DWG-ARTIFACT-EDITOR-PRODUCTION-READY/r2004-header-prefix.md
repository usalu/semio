# 🧮 AC1018 header-units prefix

Added a standalone R2004 header-bit prefix using the schema-owned DwgHeaderUnits: four BD conversions, four inline codepage TV names and two explicitly supplied unknown BL values. It writes into a caller-owned bit stream so subsequent R2004 variables can follow without alignment. Input names are validated before any bits are written. It is not a full Header section and is not connected to the guarded full-file writer.

The field order is described by local ODA section 9 and the existing older-header reader. The neutral r2004-header-prefix.json fixture specifies 132 bits including Windows-1252 text and a nontrivial BL. An independently written bit-packing oracle generated the expected bytes; WHATWG Windows-1252 decoding independently verified the non-ASCII text. The focused Rust test checks exact bytes, reader values and atomic rejection. Test request g56:15 is pending; no passing native result is claimed.

The two unknown BL values are not currently represented in the semantic header and must be retained as version-specific source metadata before lossless full Header reconstruction. Remaining fields, version gates, interleaved handles, framing and full-file independent validation remain outstanding.
