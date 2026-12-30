# Exact proof-of-concept Wasm section measurements

27 December 2026, 12:50 UTC.

Independent Node and Python stream parsers agree that the sealed main PDF core expands from 30,395,259 delivered bytes to 218,474,095 Wasm bytes. Its code section carries 199,648,468 payload bytes and 511,513 bodies. The data section has 17,437,777 bytes in two segments. The only custom section is the 92-byte producers record. This core has no name or debug section to strip. The two other PDF cores decode to 1,615 and 703 bytes, respectively.

The earlier 588 MB component investigation concerned a different artifact that did have a large name section. That result does not transfer to this release. The working gzip choice saves 1,377,948 transfer bytes with the same decoded digest. A substantial additional reduction in decoded size needs measured code reachability or target-profile work and independent browser evidence. [Compressed core experiment](PDF-CORE-FOOTPRINT-0725.md) · [Exact startup routes](OUT3-EXACT-FOOTPRINT-1235.md)

The parsers read the existing out3 bytes in bounded streams. They wrote no uncompressed core and changed neither the sealed stage nor the installed proof.
