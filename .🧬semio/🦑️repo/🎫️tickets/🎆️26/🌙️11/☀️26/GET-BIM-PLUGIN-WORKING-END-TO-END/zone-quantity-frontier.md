# House zone quantity frontier

The retained IFC4 exports agree on the first continuation after space quantities: three Semio_ZoneTotals groups at #5083–5106, each six quantities followed by an element quantity and its relation. In order, the six values are gross floor, net floor, gross volume, floor finish, wall finish and ceiling finish:

- #5083–5090, zone #3356: 66.884850362, 66.884850362, 161.795922367, 66.884850362, 121.044022719, 66.884850362.
- #5091–5098, zone #3361: 71.865656612, 71.865656612, 166.559634238, 71.865656612, 137.061921562, 71.886157879.
- #5099–5106, zone #3366: 151.230600362, 151.208433636, 356.066747083, 151.208433636, 211.280590668, 151.208433636.

The independent IfcOpenShell oracle `verify-house-zone-quantity-frontier.py` checked entity ids, labels, values, relations and zones against both historical exports and passed.

Warm `space_quantity` assigns both gross and net volume to the identical `room.volume`; the zone accumulator adds net volume. In the curved basement room the source volume remains gross room area times clear height, even though its net floor area subtracts the contained column. Consequently the room proof's unrounded index 3 is the valid zone volume input; net floor times height would be incorrect.

Warm zone totals add unrounded member rows in sorted source-space key order. The existing typed room vector supplies indexes [1,2,3,2,6,7], because its finish rows always contain the floor, wall and ceiling surfaces. The private donor `🗑️generated/ifc-original-zone-quantities.rs` captures the authored zone, validates snapshot lease, revision and execution scope, scans the complete space census one key byte at a time, and borrows only a typed matching room proof. It must retain the room proofs until consumed and the writer must separately authenticate the graph-issued zone occurrence and predecessor. Donor SHA-256: e7cd00f7f2bd3d8131f6368750db770edf8709f3657fc33deddc9a94c5600c3c. Rustfmt parsed the fragment; no compile or fixture integration was performed.

After zone groups, five Semio_DimensionValue groups occupy #5107–5121; Semio_Authoring begins at #5122.

The composed private publication and fixture delta, based on the verified 159-stage chain, is `🗑️generated/house-paid-zone-quantity-publication-delta` (manifest SHA-256 `47d86ec5cfdb328c7b553d037cb3f6feb41daa6a38b7f96f50af9d2d3511dd5d`). It retains source room owners and all three graph-issued zone owners until publication, checks source order and graph scope, and retains the final publication for the following family. The third-party IFC oracle passes on both captures; compilation and the funded runtime fixture have not been run.
