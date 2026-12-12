# BCF and IFC semantic product identity

The retained House BCF and IFC are a same-publication historical pair: cut `c9259214fb58`, Wasm `368f83f7f922`, source tree `bcda9e32d1f0`. The independent audit reports the old displaced and fresh IFC byte-identical. Their authored selections are `sr-main` and `w-b-south`; this excludes the hypothesis that different model snapshots alone explain the mismatch.

The BCF exporter hashes the bare ID using `global_id(id)` in `💬️bcf/🦀️.rs`, selection and isolate at 181–186; its import resolver (516–520) and expected table (530–532) use that same convention. IFC `🧰️writer/🦀️.rs` `Writer::rooted` hashes `global_id(format!("{entity}:{guid_key}"))`, and `🧾️context/🦀️.rs` product passes the authored ID as its `guid_key`. Stair exporter writes parent `IFCSTAIR` for `sr-main`; the separately generated flights are not the authored selected product. Wall exporter chooses `IFCWALL` or `IFCWALLSTANDARDCASE` from geometry, so a guessed fixed class is unsound.

Light run `20261210T073852406Z-68749-x7za7q` independently implements the 128-bit hash and uses IfcOpenShell GUID compression. It reproduced the retained pairs exactly:

| Authored ID | BCF bare ID | IFC entity and ID |
| --- | --- | --- |
| `sr-main` | `00nboKI_QVukttO95fV6Lp` | `IFCSTAIR`: `3jPqHTe7Iyf5Ms3g0VRTEU` |
| `w-b-south` | `1KUhIwKxPBVYA6cJgGyQQ7` | `IFCWALL`: `1vqatr$Pm4$cS0bcVOnyrR` |

Current and retained `5f47d07cc8c2` copies have identical BCF SHA-256 `a0ed85dd2a8e7f9836dcc1614aedcae356679d17fea3bf6f670302f777277add` and IFC writer SHA-256 `190242fa3826fb430e2e91a253ed7cba037aa7242a125820e6550abbbe448836`. The c925 physical source path was unavailable during this check; same-publication custody is the separate audit evidence above, not inferred from these hashes.

## Proposed production seam

Define one canonical semantic-product GlobalId in the IFC writer, e.g. `product_global_id(id) = global_id("product:" + id)`, independent of dialect, actual IFC entity name and export geometry. Retain the entity-prefixed namespace for relationships, types and other generated roots. Add an explicit rooted-with-GlobalId operation and make the authored referable-product calls use the semantic ID, while generated subproducts such as flights and roof parts keep their independent keys. Selection, isolate, import resolver and BCF expected table must all call that same helper. Test parent stair rather than a flight. This intentionally changes IFC product IDs; it is a coordinated fresh IFC+BCF publication, not a way to repair the already served historical IFC or allow old BCF to resolve to a newly published IFC.

The implementation is broader than changing the shared hash call. `product` covers most classified products, but `wall-sweeps` calls `rooted` directly; spaces and zones have their own direct `rooted` calls. Inventory every referable entry in `snapshot::classified` plus spaces/zones, and every output path (including openings, curtain walls, MEP, disabled/omitted geometry and schema variants). Prove the snapshot validator enforces distinct IDs across those categories, or explicitly detect and reject identity collisions; do not silently overwrite the resolver BTreeMap. Ensure subproduct IDs and referable IDs cannot collide in the namespace, and preserve deterministic uniqueness with domain separation for generated roots. Unknown or absent elements and omitted IFC products need explicit error/omission semantics rather than fabricated resolvable IDs. Check which openings are actually emitted independently of host walls. The resolver must describe the same emitted products rather than assume every classified entry was exported.

Regression should use a language-neutral fixture with wall, parent stair and its flights, wall variant, space, zone and relevant generated roots; validate real IFC with IfcOpenShell and BCF XML with an independent parser, cross-match selected/isolate GUIDs against the IFC GUID index, assert reverse import restores the original IDs, reject collision/absence, and check both dialects and geometry-dependent entity changes. Run real Rust exporter and importer tests once a bounded lane is available. The current BCF test comparing its helper with `global_id(id)` and its own expected table are self-consistent, not an external IFC oracle.

No production files were changed, no build or GUI was run, and the proposed seam has not been implemented or tested. The currently served cut retains the defect until a new coordinated publication.
