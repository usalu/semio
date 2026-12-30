# 🗂️ AC1018 DICTIONARY frame

Added a standalone typed R2004 base DICTIONARY writer. It preserves ordered inline codepage names, soft-owner entry references, parent, reactors, extension dictionary, cloning flag and hard-owner flag. Non-base classes/default entry, EED, extraneous references, null entry targets and other unrepresentable fields are explicitly refused. The full-file writer guard remains intact.

Local ODA section 20.4.44 and the existing R2004 reader specify the field and handle order. An independently written JavaScript parser verified all bits, two names, relation codes, handle-stream boundary and CRC of the 33-byte neutral fixture. A Rust regression compares exact bytes and decodes the dictionary with the existing reader, including refusal cases. Focused repo test-rust request g56:81 is pending; no native test or full-file round trip has passed yet.
