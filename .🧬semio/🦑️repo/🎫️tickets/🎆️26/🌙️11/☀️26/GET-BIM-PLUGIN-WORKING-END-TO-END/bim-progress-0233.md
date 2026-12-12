# BIM wall trims and finished IFC writer

## Product candidate

The combined ql candidate keeps 28 product writes and two read-only House pins. Its descriptor is `f7a2a096061d8140e8012428df86a8b678486bc9b06e707af3d6330ddcd6d092` and its patch is `05d9ce21f5ae8dd9173058c0d9d0eefee4846c4ce5e1182c561835782e878315`. The stage combiner verified that the two inputs changed disjoint files against qi. The repository stage reader verified the descriptor, patch and input pins in `20261211T023255972Z-85630-xt8f9w`. Read-only Git apply-check passed `20261211T023131785Z-84406-yl6gve`. Nightly rustfmt parsed the wall-layout owner, joins, fixture and IFC changes in `20261211T023131797Z-84407-hwiqmy`. These checks did not compile Rust.

The wall trim owner consumes previously funded Original wall bands and contacts under the same issued read, job, generation and source parent. Free and through contacts use the same cuts as the warm route. Endpoint nodes retain fixed state and advance one contact row per work unit. A row can contain both tips of the same wall. Published cuts and source custody retire through the child owner. The staged House fixture compares the complete endpoint pair to the warm route and asserts funded closure and unavailability after closure. It exercises one node and one free endpoint. It does not independently establish the full previous warm join behavior.

The authored straight-line geometry oracle compared 640 offset intersections and 320 through-extension side selections against Shapely in `20261211T023151887Z-84761-lq0ef2`. Coverage still needed includes comparison with qi for all-butt nodes, mixed through ties, crowded nodes, equal angle ordering, authored miter limits and curved faces. Cold ties rely on the same lexical key order as the warm map. The budget should be checked with a test where both ends of a candidate band are within tolerance.

The IFC writer now rejects a poll after its staged state has been consumed. Existing IFC2x3 and IFC4 House regressions were extended to assert the refusal after success. See `ifc-finished-writer-stage-0228.md` for the separate stage evidence.

## Runtime and source custody

The checks ran against local source and a candidate in ignored ticket storage. No product files were applied. A workspace-origin source cut with these postimages and actual receipts is still required. The staged trim owner has not reached mounted IFC. Links, intersections, attached surfaces, complete layout and mounted consumption remain open. No Rust acceptance, corrected browser publication, authenticated Stdio job, native renderer flow or paired IFC and BCF output ran in this pass. The local Warden showed about 3.1 GiB available and kept the disk collector idle; the geometry oracle was admitted as a 512 MiB tool query. The two retained historical source cuts remained live at the start of this pass.
