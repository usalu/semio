# Issued Straight Beam Sweep Stations: VY

For a finite nonzero line the warm general sweep creates two stations: the authored endpoints, the perpendicular of the line tangent at 0 and 1, unit scale, and fractions computed using the original ordered length expressions. VY moves that construction to a fixed-size shared helper and routes the existing warm single-line sweep through it. Curved, multi-segment, invalid or zero-length paths retain the general station code.

The US/VO beam plan exposes those same stations only after checking its issued source and ordinal and charging a work unit. The staged House test checks its endpoints and refusal of a wrong ordinal. A geometry test compares every station field bit-for-bit against the original general path, including the House line, signed zero, varied magnitudes and 1,024 seeded lines; it also checks fallback for degenerate and curved input. Neither Rust test was compiled or run.

This is station preparation only. Ring processing, triangulation, triangle emission, volume/bounds accumulation, and funded IFC publication are not implemented by this stage. The cold IFC gate remains unchanged. VY uses VW's beam sources; the geometry sources were checked out from live and matched the VW fallback. No live source was edited and no Cargo build was started.
