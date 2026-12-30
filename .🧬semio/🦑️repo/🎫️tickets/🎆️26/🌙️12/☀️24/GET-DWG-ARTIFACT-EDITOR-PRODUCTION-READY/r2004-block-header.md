# 🧱 AC1018 BLOCK_HEADER frame

Added a standalone constrained R2004 BLOCK_HEADER writer for internal, non-anonymous blocks. It retains explicit ownership, xref relation, base point, marker/owned/layout and insert references, description, flags and inline codepage strings. Source-only 64-flag and xref index are required as explicit parameters. Preview bytes are also explicit but must be empty; anonymous and external blocks, R2007-only settings, EED and unrepresented references are refused. The full-file writer guard is unchanged.

Local ODA section 20.4.52 and the current R2004 reader specify field and handle order. An independently written JavaScript parser verified all bits, owner and child handles, stream boundary and CRC of the 34-byte neutral fixture. A Rust regression compares exact bytes, reads the typed table record with the existing decoder and tests refusal cases. Focused repo test-rust request g56:96 is pending; no native test has passed yet.

The xref table flags are currently skipped by the semantic reader; full source round trip requires retaining them. Preserved preview bytes, anonymous-marker naming, external-reference semantics, other objects, the Header section and whole-file section/container integration remain outstanding.
