# Structural member quantity source

IfcOpenShell independently read both historical captures `acceptance-1796803866284-2d4b3063/Family-House.ifc` and `house-content-preview/ifc-flight-without-body.ifc`. Both agree on the following rows, in the order length, cross-section area, gross volume:

| IFC member | Values |
| --- | --- |
| #1733 | 0.315, 0.002, 0.00063 |
| #1752 | 0.95, 0.002, 0.0019 |
| #1771 | 2.75, 0.002, 0.0055 |
| #1790 | 2.115, 0.002, 0.00423 |
| #1809 | 2.215, 0.002, 0.00443 |
| #1828 | 4.2, 0.002, 0.0084 |
| #1847 | 0.615, 0.002, 0.00123 |

The first set is #4713–4717. The source-owned wall sweep basis has authenticated sweep, host, run and extrusion length. The warm rectangle section is computed in the same four-point shoelace order, without allocating its general polygon vector. The scoped donor uses the original revision, lease, operation, generation and source parent, and writer publication must separately authenticate the issued member graph receipt.

Column #1864 quantities are [2.06, 0.022167078, 0.04566418, 0.04566418], and beam #1872 quantities are [6.4, 0.00371848, 0.023798272, 0.023798272], for length, cross-section area, gross volume and net volume. No column or beam source proof is staged here. The member donor passed rustfmt parsing; compilation and integration were not run.

A circular plumb column source donor has now been staged. It captures the paid physical type lookup and paid own/target storey lookups, evaluates the warm two-bulge profile area and vertical extent, and retains the authenticated snapshot scope. It has only been parsed by rustfmt. The beam plan proves an unjoined straight geometry, but the warm net volume comes from mesh volume accumulation; a paid mesh-volume proof or proven output-rounding bound is still required.

Beam audit: independent Bun translations of the warm triangulator and paid ear-clip state machine produced identical 10-triangle order for the actual House I profile; see `beam-earclip-reference.js`. Independent IfcOpenShell geometry gave volume 0.023798272000000033. The draft cursor now computes positions from sealed plan top and stations without repeated storey-key lookup, and rejects a zero top pending exact signed-zero handling. Full Rust cursor execution and bitwise volume parity have not been verified.

First attic slab #1881 has width 0.3, perimeter 36, gross and net area 80, gross and net volume 24 in the historical IFC capture. A ticket-private proof lends the existing paid unholed quadrilateral and depth, then computes the warm area and perimeter in authored order. Its source has only been checked by rustfmt.

The original straight-slab draft was replaced because framework loop measurement materializes temporary segment vectors. The replacement cursor accumulates one bulged segment at a time in authored ring order, including holes, against the scoped preparation. The four first slab IFC profiles are a straight unholed quad, curved unholed outer ring, and two curved outer rings with one inner ring each. IfcOpenShell returned zero for its geometry volume evaluation on these historical products; that output is not usable as an independent slab-volume check. The captured quantity rows remain the numeric oracle.
