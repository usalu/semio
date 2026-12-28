# Native extension inspection proof

## Shipped path

The CAD Pages entry imports the CAD runtime subscriber before `bootFrameworkOsDev`. The host publishes the accepted `cad.computer` pack to the editor receiver; `CadConfig.contributions_json` retains that roster. The editor's `render_body` now reads accepted module/stat IDs and passes them to the native inspection panel.

When `spatial-shape` supplies `spatial.shape.geometry`, the no-selection inspector shows native `objectCount`, `solidCount`, `totalVolume`, `totalSurfaceArea`, and `sizeX/Y/Z` rows. The object count comes from the existing Shape pane census; the other values use the exact original B-rep snapshot geometry path and the bounded weak composed-pane cache. With an empty contribution roster, the Shape stat rows are absent.

## Fixture and current validation

`📌️panels/🔍️inspection/🧪️tests/🔬️unit/🧫️fixtures/🔌️shape-geometry-contribution.json` carries enabled and disabled neutral host payloads. Its Rust regression checks accepted roster parsing, exact module/stat gating, and every rendered Shape output against the native measure result. The inference leaf's B-rep fixture test independently checks unique solid count, volume, face area, and 3D bounds for a scaled and rotated box. Independent Python oracles passed for the neutral payload and the scaled-box values `(24 m³, 52 m², 3 m, 2 m, 4 m)`.

No Rust test or build was run during this change because the CAD guest compile is active. The source regression is written but awaits the existing compile/test lane. The browser witness is `native-extension-inspector-run.mjs`; run it with `repo tools exec --light node -- <script> <candidate-url>` once the final candidate is available. It requires successful ordinary release-scoped descriptor GET responses (not a HEAD probe or component factory JS load), checks each descriptor's exact app/module computer declaration, then verifies finite numeric Shape, Energy, and Structure inspector rows. Its syntax check passed with `repo tools exec --light node -- --check`.

## Scope boundary

The TypeScript Shape stat's seven output keys are represented by the native Shape rows. Native Energy and Structure rows are separately gated by their exact module/stat pairs and use the accepted AEC stat definitions and original snapshot geometry. These estimates are not claims of FEM or thermal simulation parity.
