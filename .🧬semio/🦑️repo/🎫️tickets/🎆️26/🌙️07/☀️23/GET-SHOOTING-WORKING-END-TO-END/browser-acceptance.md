# Browser acceptance harness

Serve a fresh Pages package over HTTP, then run from the workspace root:

```sh
CHROME_PATH="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-SHOOTING-WORKING-END-TO-END/browser-acceptance.ts" http://127.0.0.1:18743/ "/Users/ueli/Documents/3d-to-2d.semio-tech.com/mesh/🏚️abbau-aufbau/👈️hexagonal-cut-concrete-forest-left.glb"
```

Set `CHROME_PATH` to an installed browser where Playwright Chromium is unavailable. Forest mode uses the real file chooser, checks that the named asset appears and changes the 3D canvas, decodes the PNG export in Chromium, parses SVG geometry, and checks the PDF header and length. It exports an archive, opens it in a fresh browser context, and checks that the forest asset and canvas appear. Screenshots and exports are saved under `🗑️generated/browser-acceptance` for visual comparison.

On the previous Pages package the test failed as expected: the UI reported `This is too large to send as one request` on the 86,112-byte forest model. No fresh package was available for a positive run.

Use `--baseline` in place of the model path to exercise export selectors against the default scene without import. On the prior Pages package, this mode passed: SVG had two geometry elements, PDF had 3,320 bytes and a PDF header, and the 256×256 PNG had 8,549 nontransparent pixels and 13 distinct colors. The forest test still failed at the expected request-size rejection. The asset command derives its display name by removing the known extension case-insensitively; the filename stem assertion follows that source rule.

### Independent baseline PDF rendering

Poppler reported a single 191.999 × 191.999 pt PDF 1.7 page and rendered it at 144 DPI. Both the resulting image and sampled PNG export show the same centered base model with visible shaded surfaces and no apparent edge clipping. After resizing the PDF render to 256 × 256 with Sharp, the masks share 8,357 of 8,625 foreground pixels (96.89% intersection over union). The PDF mask used an RGB channel below 235 on the white page and the PNG mask used alpha above 128. This check covers the earlier Pages package and default scene. The forest import and current package still require the release run.

The forest input has one GLB scene root, one mesh, and 57 triangle primitives with 958 indexed triangles total. Its untransformed position accessors span approximately 10.80 × 3.00 × 4.68 model units. These baseline properties were read independently from the GLB 2.0 JSON chunk. They give the reviewer an independent geometry and extent reference once the fresh import succeeds.

The baseline now uses pointer controls to change the active shot shape from Rectangle to Ellipse. Against the previous Pages package, a second SVG export differed from the first and contained an ellipse element; the complete baseline including PDF and PNG checks passed. This proves an output change, not a separately isolated preview change or camera interaction.

Save/reopen baseline on the prior Pages package: `Save File` downloaded a `.ops` JSON file containing the Ellipse edit. `Export Document` downloaded a `.semio-archive`; importing that archive in a fresh browser context restored the Ellipse shot, and the complete baseline passed. A prior attempt mistakenly fed the `.ops` file to archive-only `Import Document`; its Rectangle result was an invalid format pairing and is not evidence of persistence failure. The `.ops` file was checked as JSON but not reopened through an Open File route.

Separate saved-file probe: on the prior Pages package, the File menu contained Save File, Recent Documents, Import 3D model and Import Document, but no visible `Open File` item (exact-text count zero). Selecting Recent Documents did not expose an Open File option in the observed page. Consequently the `.ops` download was not reopened and no result for that route is claimed. Current ShellHost source routes natural files by catalog descriptors and extension fallback; the current Shooting artifact declares native extension `shooting`, while its Save File action names `shooting.shooting.ops`. The current snapshot DSL grammar declares `shooting` and examples begin `semio shooting.shooting.dsl v1`; the downloaded `.ops` was JSON. This source comparison identifies a potential mismatch, not a demonstrated resolver rejection in the old package.

The forest mode now logs validated SVG, PDF and PNG evidence before exporting an archive. It imports the archive in a fresh context and requires the forest asset label and a visible canvas, saving `reopened.png` for inspection. TypeScript syntax passed Bun transpilation; the positive forest archive check awaits the fresh package and has not been run. A visible canvas and label do not alone establish geometry fidelity.

For the fresh package, run `--release-baseline` and forest mode. The release baseline requires exactly one Export Snapshot JSON action and checks that `shooting.snapshot.json` contains the Ellipse edit. It waits for the decoded icon preview to change after the shape edit, checks that a PNG preview decodes after a format switch, and verifies that a wheel gesture changes the live 3D camera pose. The harness passed TypeScript transpilation. The release baseline and positive forest archive round-trip await the new package. `--baseline` can compare historical packages that lack the snapshot action.
