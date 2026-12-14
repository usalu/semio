# Wall Quantity Frontier

After the four storey quantity groups, House wall #503 has eight scalar quantity rows #4243–4250, an element quantity set #4251, and its property relation #4252. Both historical captures passed the independent IfcOpenShell oracle `verify-house-first-wall-quantities.py`.

Private shared scalar and rooted quantity row extensions and a first-wall publisher passed rustfmt parsing. The proposed wall source proof currently lives in the wall-layout crate, which directly depends on the examples crate containing the writer. Therefore the writer cannot import that proof without a dependency cycle. A writer-private sealed trait also cannot be implemented by the separate wall-layout or upper exporter crate. Moving the authenticated proof contract into a shared lower crate, or moving the source calculation into the writer's lower dependency boundary, is necessary before this publisher can be integrated without accepting arbitrary caller-supplied values. The proof's numerical parity, the donors' types and the integrated fixture have not been verified.

## Chosen borrower boundary

The integrator selected the existing trusted borrower-contract convention: examples defines the public quantity-source trait, wall-layout implements it for its concrete source-scoped proof, and the upper export entry accepts that concrete proof. The examples writer therefore does not depend on wall-layout. This does not make the low-level public trait sealed; the concrete upper entry is the intended production boundary. The revised writer and layout implementation were staged privately and passed rustfmt parsing. Numerical source parity and integrated compilation remain unverified.

## Sequential wall publisher

A private revision replaces the first-wall-only owner with a source-ordinal owner that accepts either the completed storey publisher for ordinal zero or the verified preceding wall publisher for the next ordinal. It retains the existing graph, source-value and per-row checks. The revision passed rustfmt parsing but has not been type-checked or fixture-run. IfcOpenShell independently verified the first three captured House wall groups and their exact values, graph references and GUID parity across both historical captures.

## Curved Basement Bay

The fifth House wall is uncut Basement Bay #611. Its eight quantity rows are #4283–4290 and the set and relation are #4291–4292. `OriginalCurvedWallProof` retains the exact joined plan and storey-relative height; `OriginalWallShapes` lends the same authenticated shape, including axis length, wall offsets and thickness. The private geometry donor captures those values under the original source scope and delegates layer normalization to the shared constant-wall accumulator. Its upper hook must run while the bay carrier's proof remains alive. The donor and hook passed rustfmt parsing but have not been type-checked or compared to generated fixture quantities. IfcOpenShell verified the captured rows in both historical House files.

## Cut curved bays

Ground Bay #706 and Upper Bay #847 each have three 0.9 by 1.6 metre windows. The captured union deducts 4.32 square metres from each wall's gross side area. Their quantity groups are #4353–4362 and #4463–4472 respectively; the independent IfcOpenShell oracle verifies both captures.

Private donors stage a full curved-host geometry capture, reuse the inherited flat-height valid-cut union for the opening rectangles, and extend the shared constant-wall layer accumulator with the warm curved-axis midpoint scale. Separate fixture fragments retain both completed sources and chain Ground Bay after the first eleven wall groups. These donors passed rustfmt parsing but have not been type-checked, fixture-run or proved numerically against the generated output.
