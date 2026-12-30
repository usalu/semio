# 📐 AC1018 paper-space geometry prefix

ODA section 9, printed page 76, and the older Header reader agree on 3BD INSBASE, EXTMIN and EXTMAX, 2RD LIMMIN and LIMMAX, BD ELEVATION, then 3BD UCSORG, UCSXDIR and UCSYDIR. The standalone encoder validates all vector lengths before writing and preserves IEEE negative zero. It stops before the next hard-pointer UCSNAME handle; PUCSORTHOREF, PUCSORTHOVIEW, PUCSBASE and six orthographic origins are outside this slice. No full-file guard changes were made.

The neutral fixture r2004-header-paper-geometry.json includes an unaligned three-bit prefix, compact BD values and nonzero positive and negative raw doubles. A separately implemented DataView-based bit reader verified all coordinates and the 297-bit boundary. The Rust test checks exact bytes, the repository reader and atomic failure on invalid coordinate lengths. Native execution and independent DWG application validation remain outstanding; no Cargo job was started.

The snapshot records geometry as floating-point values but does not retain original BD compression choices or UCS handle wire codes and lengths. Preserve those wire forms separately when exact byte reconstruction is required; the following UCS relations also need their original metadata and semantic validation before integrating a complete Header.
