# g1-framework fork A: text alignment, viewer stage, expression conformance

Status of verification: the probe, the typecheck and the parity runs were queued behind other agents on a memory-starved machine ("[capacity] waiting ... not enough free memory", 14+ jobs ahead, more than an hour). Only the alignment case completed a probe (blocking=0, before the final adapter edits to the other two). Everything else is statically reviewed and unverified at run time.

## 2d text `⚓️alignment` (`@oracle-chromium-native-canvas`)
- Feature: tagged (`@capability-drawing-text-alignment`, `@comparison-ordered-json-v1`), two outlines with `id` cells (`placement-*`, `authored-fonts-*`), differential, quick.
- Adapter: `🟦️.ts` (`defineTestAdapter`), subject = `paintDrawingScene` bundled with esbuild and painted in Chromium; oracle = Chromium's native canvas `fillText` driven through Playwright; both project a 64-bit pixel digest and the inked pixel count. The legacy test (vitest, `launchChromium` import) is replaced in place; its entry in `◻️2d/🧪️tests/🎚️config/🟦️.ts` was removed.
- Oracle registered at `◻️2d/📝️text/🔮️oracles/🔣️.json` (playwright 1.64.1, the installed version). `🔒️dependencies.json`: playwright reclassified `["test-oracle"]` with `oracleIds` (it was `repository-tooling`).
- Probe: blocking=0. Run: not executed, Chromium is not provisioned on this machine (no ms-playwright cache) and the queue was blocked.

## 3d viewer `🎭️stage` (`@oracle-three-solid-geometry`)
- Feature: five scenarios (raw geometry, merged libraries, instances, skinned instances, dynamic vertices and capacity), `@capability-model.viewer.stage`, `@comparison-model-viewer-float-v1`.
- Adapter `🟦️.ts`: subject = Stage, `sceneOfGeometry`, `mergeScenes`, software backend; oracle = three.js (Box3, computeVertexNormals-independent bounds, BufferGeometry counts, SkinnedMesh.getVertexPosition, Vector3 distances for back-to-front order, Triangle areas). Legacy vitest assertions became projected values (layout numbers, booleans for pixel equality, ordering, RangeError names).
- Honest limit: "pixels equal the one-document world" and the tint/prefix booleans have no independent third-party renderer; the oracle states them as laws (`true`), the subject must reproduce them.
- Manifest `🧊️3d/🗿️model/🔮️oracles/🔣️.json`: `three-solid-geometry` gained capability `model.viewer.stage` and profile `model-viewer-float-v1` (absolute 5e-5, new in `comparisonProfiles`).
- Probe and run: not completed (capacity).

## expression `📜️conformance` (`@oracle-expression-python-ast-networkx`)
- Feature rewritten as six fixture-driven scenarios (syntax-trees, canonical-text, syntax-errors, kinds, values, parameters); the former Examples tables are covered by the committed fixtures (syntax 371, kinds 346, evaluation 444, parameters 60 rows).
- `🐍️.py`: pytest module converted to oracle handlers (`def adapter() -> Adapter`) using `ast`, `math`, `decimal`, `networkx`, `jsonschema` (tree schema laws are checked inside `syntax-trees`). `🦀️.rs`: legacy cargo test replaced by `pub fn adapter() -> Adapter` with `#[cfg(feature = "sut")]` subject handlers on the host's own `Json` (no serde); values are projected rounded to 12 significant digits on both sides. The `[[test]]` and dev-dependencies of the crate `Cargo.toml` were removed, and `🔬️rust-package-commands/🟦️.ts` no longer runs the pytest file.
- Oracle registered at `🧮️expression/🔮️oracles/🔣️.json` (networkx 3.6.1 plus jsonschema 4.26.0); `🔒️dependencies.json` oracleIds updated for both. `referencing` stays an undeclared transitive of jsonschema.
- Weak spots: `canonical-text` (property) and `syntax-errors` (conformance) answer from committed specification vectors, since Python has no counterpart for the Semio printer or error spans.
- Probe and run: not completed (capacity); the Rust adapter was never compiled.
