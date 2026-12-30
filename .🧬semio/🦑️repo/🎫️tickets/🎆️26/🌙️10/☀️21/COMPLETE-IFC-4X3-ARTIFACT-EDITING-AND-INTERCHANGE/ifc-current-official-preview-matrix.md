# Current IFC4.3 official preview coverage

The ordinary production TypeScript geometry entry point parsed all 46 IFC4X3_ADD2 files under the repository's official fixture directory. It rendered bodies in 33 files, produced 96 product entries across the set and emitted 23,520 triangles. Twenty-one files had no diagnostics. This is a geometry API census of the existing package fixtures. The API counts exclude the browser's separate reference-axis overlay and texture source previews, so the 13 files without rendered bodies do not all represent missing solids.

- Both official curve-parameter samples have three absent extrusions. The separately owned candidate begins with the explicit two-segment semicircle and the declared geometric-context join tolerance. Independent IfcOpenShell grounds the degree/radian parity. The three-arc and partial-ellipse profiles remain separate geometry cases.
- A fixed-reference sweep and a sectioned horizontal solid share the same alignment-derived directrix. Linear signal placement also needs the real alignment evaluator. Their sample records justify a reusable verified evaluator.
- The reinforcing assembly has 34 unresolved reinforcing bodies. The basic slab renders. An independent directrix audit measured overlaps and non-tangent joins in the source, so a naïve circular sweep would be incorrect. [Reinforcement evidence](ifc-reinforcement-directrix-audit.md)
- The structural curve member file uses reference topology edges and vertices. A true wire preview depends on established model/product placement ownership. Advanced BRep still accounts for two separate samples.

Reproduction uses `ifc-current-official-preview-matrix.ts` through the repo Bun wrapper. Receipts `20261229T164755562Z-73121-7borhd` and `20261229T164833024Z-78133-kzujm3`. Detailed generated evidence is in `🗑️generated/ifc-current-official-preview-matrix.jsonl`.

## R217 recheck

The ordinary R217 geometry route opened the same 46 sources and rendered bodies in 35. It emitted 102 products and 24,188 triangles. The two official angular-unit files are the only cases whose diagnostic-code counts, product counts, or triangle counts changed from the earlier census. Each now renders all three placed extrusion bodies and reports one orientation recovery warning and three Axis-item warnings. The other sample limitations in the initial census remain independently scoped. Receipts `20261229T173318467Z-77510-nu7n7q` and `20261229T173448181Z-27684-9cycsk`.

## R232 recheck

Ordinary R232 parsed the same 46 sources, rendered bodies from 36, emitted 127 products and 27,700 triangles, and found 21 clean files. This matches the post-signal matrix. Receipts `20261229T191757783Z-58771-vsacgp` and `20261229T191816030Z-61196-p1jff3`. The unbound texture samples are covered through the separate browser type-preview route. The remaining no-body samples include advanced BReps, directrix sweeps and the reinforcement/topology gaps.
