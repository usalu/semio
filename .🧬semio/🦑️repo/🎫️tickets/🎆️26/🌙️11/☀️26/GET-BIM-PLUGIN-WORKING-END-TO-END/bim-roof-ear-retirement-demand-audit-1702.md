# Roof ear selected retirement audit

Read-only audit of canonical 1702, using its unchanged 1642 roof-ear object 0284523a330573fde8bbb33ae6aae21cb1ddcea9070b15118d41e8bbe951326e and slab object f1277864d244ad46b41b9d9d398c87ee682c957999a887692c6d9f73776b0b03. No build or runtime execution.

OriginalFlatRoofEarNodes::close_slot in element-solids/roofs/original-flat-ear lines 117–127 chooses exactly one next operation in this order:

1. Before closing, copy size_of::<bool>(), release 0, depth 1.
2. While pending node exists, copy size_of::<Option<OriginalHoledSlabBridgeNode>>(), release 0, depth 1.
3. While ear exists, delegate to IssuedHoledEar selected demand.
4. While rows are nonterminal, delegate to rows.retirement_demands(body), preserving its copy, capacity, release and depth verbatim.
5. Copy size_of::<Option<OriginalFlatRoofEarNodes>>(), release 0, depth 1.

IssuedHoledEar::close_slot in element-solids/slabs lines 1869–1878 selects, in order: pending triangle, pending deferred triangle (each copy size_of::<Option<[u32;3]>>(), depth 1); deferred.retirement_demands(body); triangles.retirement_demands(body); and finally copy size_of::<Option<IssuedHoledEar>>(), depth 1. The six optional (index, bridge-node) probe snapshots, optional deferred snapshot, optional triangle snapshot, clipper and scalar state are inline and their bytes are included in the final ear wrapper copy; the implementation does not retire them as separate owners. An exact nested quote must be exposed by the slab-owned IssuedHoledEar implementation because its fields are private there. OriginalHoledSlabBridgeNodes::close_slot lines 2075–2091 shows the same nested order.

InferenceValues::retirement_demands(body), framework OS inference/values lines 126–127, quotes the actual next payload or source-loan return. close_step lines 129–157 calls selected_demand using the granted copy-byte body, then returns the source. Never replace the returned depth or capacity/release fields with guesses. terminal_is_empty includes rows, parent backing, payload retirement and source.

Active reserve is separately funded. InferenceValues::admit_source_step lines 76–85 yields after issuing the source loan and only returns true on later replay. initialize_step lines 87–108 first records extent, then performs one fixed-page reserve_capacity_one_funded or one vacant-row publication per turn. It returns true only after all rows exist. Therefore the roof owner phase debit after true can fit a one-item turn; do not combine a successful source loan or page reserve with a second debit. The same replay logic applies to ear triangle and deferred backing initialization. In-progress node probes are inline; backing rows use their own funded page admission.

The selected-demand stage prepared by roof_source_audit was reported as bim-roof-ear-retirement-demands-1702-delta manifest c1c99ef95070768d354d98e4fba746df7c6ffaff53205b60845bb91bdf2723ce; this audit did not independently verify that stage.
