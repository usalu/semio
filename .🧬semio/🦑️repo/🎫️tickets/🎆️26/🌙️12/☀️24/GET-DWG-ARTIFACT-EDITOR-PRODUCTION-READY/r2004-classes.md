# 🏷️ AC1018 Classes section

Added a standalone R2004 Classes section writer, including the maximum class BS, marker, inline codepage strings, class fields, byte length, CRC, closing sentinel and eight zero bytes. It validates field widths and preserves both reserved values. It is not connected to the whole-file writer; the version guard remains.

The local ODA specification section 10.2 and archived LibreDWG encoder both specify BS for R2004 class DWG and maintenance versions. The existing inline class reader used BL for those two fields; it now reads BS. The neutral r2004-classes.json fixture uses version 256 to distinguish those encodings. An independently written JS bit-packing and CRC oracle generated the fixture, and WHATWG Windows-1252 decoding independently verified the names. The Rust regression compares full bytes and decoded classes, empty sections and an unrepresentable name.

The focused regression and existing independently generated older-version file test are pending in repo test-rust request g49:106. No passing native test or full-file writer is claimed.
