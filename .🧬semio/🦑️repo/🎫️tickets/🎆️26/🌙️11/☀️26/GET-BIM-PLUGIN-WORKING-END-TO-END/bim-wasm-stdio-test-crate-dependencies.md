# BIM Wasm Stdio Test-Named Crates

The captured `wZA48gd` `unit-graph-prototype-00-lean.json` has root `semio_hub_bim_component`, `mode=build`, target `wasm32-wasip2`, and no features for the paths below. Cargo's target metadata `test: true` describes whether a library supports testing; it is not evidence that these units run a test harness.

Shortest paths from that graph:

- BIM component → BIM hub → BIM model → BIM House examples → CSV snapshot → TXT artifact → `semio_s_artifact_stdio_txt_tests`.
- BIM component → BIM hub → BIM model → XML artifact → `semio_s_artifact_stdio_xml_tests_2`.

Both stdio artifact manifests in frozen `/Users/ueli/.lv/o/3f08/c/c9259214fb58` declare the named crates in ordinary `[dependencies]`, not `[dev-dependencies]`; neither edge is behind a feature. They are named as tests but are path-preserving component carves that also own runtime code. TXT's root reexports `TxtApps`, artifact declaration/registry, codecs, editor and viewer from `txt-tests`. XML's root reexports `xml_any` and `xml_valid` editors and the valid viewer from `xml-tests-2`; its carved root mounts their actual source files. The actual tests inside those crates use `cfg(test)`, whereas the crates' non-test runtime modules compile in this production graph. A simple move of these crates to dev-dependencies would break public runtime exports.

The production graph has 260 incoming edges to the XML artifact facade, 249 from BIM model units. TXT has three incoming edges, from CSV snapshot, CSV editor, and IFC 2x3 base. A graph reachability check confirmed that removing only the direct BIM-model-to-XML edge or only the CSV-snapshot-to-TXT edge leaves both named test crates reachable. TXT snapshot is referenced by CSV/IFC serialization code, and BIM SVG/gbXML/BCF use XML snapshot types and codecs. Root examples are an intentional product demo path; the wide facade dependencies are potentially unnecessary compile baggage, but their names alone do not make the owned editor, viewer, registry or codec code tests.

A correctness-preserving future optimization should prune or generate precise manifest dependencies for actual crate sources, route codec-only consumers to the narrow existing snapshot/codec owners, and place mounted editor/viewer/registry production code under production-owned package names. It must compare the complete reachable graph and validate IFC, SVG, gbXML, BCF and TXT app/registry behavior; no safe one-line removal was proved. This analysis did not measure how much the resulting graph or actual runtime output would shrink.

Evidence: graph BFS run `20261209T051310793Z-55473-xckhxt`, manifest/source inspection `20261209T051317370Z-55607-z2dbo6` and `20261209T051327966Z-55756-62fub3`, consumer counts `20261209T051420345Z-56812-4o1wy9`, and single-edge counterfactual `20261209T051435392Z-57059-lossrd`. No source was changed and no build was started.
