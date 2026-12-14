# Bay roof layer volume source

IfcOpenShell independently read both historical captures: Bay layer products #1965, #1971 and #1977 have gross volume quantities 0.022679812, 0.453596248 and 0.408236623 respectively in #4795–4803.

The warm quantity implementation sums signed tetrahedral contributions in source triangle order using original world coordinates and then groups them by layer and material. The IFC mesh donor applies a storey-local Z shift and first-occurrence vertex welding, so its welded coordinates cannot independently certify bitwise parity with the warm world-space sum.

The ticket-private integration fragment enables an optional volume accumulator inside the existing paid pre-weld triangle owner. Each nondegenerate world triangle contributes before the IFC coordinate shift, with the accumulator included in that triangle's existing retained update. A scoped compact proof can be captured after the weld completes and before retirement. The borrowed writer source must be paired with the issued layer product receipt.

The fragment is not compiled or replayed. Its scope is the existing flat-roof single layer-group route; merged group cases require additional proof.
