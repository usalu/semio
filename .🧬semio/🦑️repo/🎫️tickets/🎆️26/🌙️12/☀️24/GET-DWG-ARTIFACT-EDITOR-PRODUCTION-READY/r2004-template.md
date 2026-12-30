# 📐 AC1018 Template section

Added a standalone R2004 AcDb:Template section encoder: little-endian RS byte length, inline codepage description bytes and RS measurement. This follows the local ODA specification section 22, which identifies the section as mandatory from R18. The encoder reuses lossless codepage conversion and rejects NUL, unsupported pages, unrepresentable characters and descriptions longer than 65535 bytes. It is not connected to the whole-file writer; the version guard remains in force.

The neutral r2004-template.json fixture covers Windows-1252, UTF-8, an empty description and both measurement values. A separate DataView and WHATWG TextDecoder oracle independently verified all three byte sequences and length boundaries. The Rust regression compares exact bytes, decodes them using the existing reader and checks unrepresentable and oversized descriptions. Focused repo test-rust request g49:130 is pending; no passing native result is claimed.

Remaining integration includes an R2004 AcDb:Header variable stream, correct R2004 auxiliary-header schema and profile, compatible object/common/entity/table writers including inline text, section and object-map integration, version-specific New and named-example paths, and independent whole-file encode/edit/reopen validation. The previously added frame, inline TV, classes and summary encoders also remain unintegrated.
