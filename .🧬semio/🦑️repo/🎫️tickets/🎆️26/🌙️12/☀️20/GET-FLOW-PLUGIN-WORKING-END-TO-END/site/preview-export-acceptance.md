# Preview export acceptance

The new `preview-glb-export` case runs in both candidate languages through the existing fresh browser contexts. It inserts the public `brep.mesh.box` operator, sets its width to 2.5, selects it, waits for its real geometry and world draw in the shape preview, inserts the localized GLB export widget via palette search, connects `meshOut` to its unnamed input using the accessible connection UI, and invokes the localized inspection-panel export. It waits for the real browser download and checks its `.glb` name and completion.

The independent TypeScript reader checks the glTF 2.0 magic, declared container and chunk lengths, JSON asset and triangle primitive, buffer-view ranges, position and index data, finite coordinates, three-dimensional extent, authored width, and index validity. It requires at least eight vertices and 36 triangle indices for the box. A small independently constructed box fixture and SQLite count oracle exercise the reader; corrupt magic, length, indices, and degenerate geometry are rejected.

SVG needs an additional `draw.export.svg` operator: the download widget accepts SVG text, not the drawing directly. This scope adds GLB alone; PNG requires a PNG-valued image input. No output format is claimed tested until the published candidate run completes.

Validation: `repo tools exec --light bun -- test ./<ticket>/site/glb-acceptance.test.ts` passed (1 test, 5 assertions); `repo tools exec --light bun -- ./<ticket>/flow-acceptance.ts --dry-run` passed, including localized GLB catalogue, geometry port, and inspection action checks. The dry run uses a stand-in page and does not exercise candidate export. No production code was changed.

A selective diagnostic uses a positional served origin with `--only=preview-glb-export`; the full receipt-bound run uses `--candidate=<folder>` without `--only`.

Final reader-test run: `20261229T120445306Z-75524-evy01a`; final dry-run: `20261229T120445311Z-75525-rje8te`.
