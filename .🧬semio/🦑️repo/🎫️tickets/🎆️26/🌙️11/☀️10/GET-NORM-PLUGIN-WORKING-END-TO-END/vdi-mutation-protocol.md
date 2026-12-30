# VDI 3805 mutation protocol

The Base WASI compiler reported E0080 because the binary codec resolves the authored change-product-records kind through the protocol, which contained only 19 of the 20 mutation kinds. Both the schema and the binary and text codecs already implement this kind.

The mutation protocol now declares change-product-records as tag 19 with a byte payload. Tags 0–18 are unchanged. The production protocol SHA-256 changed from dca36b7daa15c187a3ddf7a6d2589549e4df15a14c6d54cbdf3c65fe334917db to 2b60943764b8c863b0e72609c5962c64efee59c08357edf2c2cbccee06634f0f.

The companion vdi-protocol-law.mjs compares the authored schema catalog, binary codec references, and protocol through independent SQLite set and uniqueness constraints. Red run 20261221T002746253Z-20336-r5lu6l identified precisely the missing kind. Green run 20261221T002755451Z-20824-2qno2j reports 20 kinds, 20 unique records, and tag 19. Full Base compilation remains the coordinating agent’s responsibility.
