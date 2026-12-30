# SVG embedded image proxy admission

The Layout SVG exporter used the original-image custody route for managed originals. For an image with a snapshot preview proxy, the paint planner made a dummy raster and the SVG encoder wrote the proxy string directly into `href`. A malformed data URL could make the entire SVG unrenderable. A remote URL also let an exported SVG depend on a network resource even when the file was copied elsewhere.

The [proxy scanner](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/🖼️original-image/📎️svg-proxy/🦀️.rs) admits only an embedded image data URL with standard padded base64. It checks PNG, JPEG, GIF, and WebP signatures and preserves base64 SVG image transport. It reuses the first-party base64 codec, retaining only an offset between bounded work turns. A rejected proxy produces the existing visible placeholder and `layout.export.image-unreadable` diagnostic. Managed originals continue to use their retained byte reader. PDF and PNG continue to use their raster decode paths. The admission verifies the data URL and raster signature. It does not decode completed raster payloads or parse the nested content of an SVG proxy.

The [neutral export fixture](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/🧪️tests/🗂️pages/🔣️.json) includes a valid embedded PNG, a remote reference, a false PNG signature, a misplaced padding byte, and a malformed attribute value. The pinned Rust compiler parsed the edited engine and test files and compiled the actual scanner and first-party base64 codec together. All five cases passed at 1-, 2- and 64-quartet budgets in `20261227T075232953Z-83346-ix6yan`. The external oracle checks the SVG attribute with Fast XML Parser and rasterizes it with Sharp. It read the embedded pixel `[32, 96, 224, 255]` from a reference SVG in `20261227T075156954Z-81591-21wk9u`. It rejected an SVG containing the old verbatim malformed attribute in `20261227T075242571Z-83678-xcmqpp`. Sharp independently rejected that source at XML parse time in `20261227T075306293Z-84736-9e8d4o`.

The application integration test drives the normal SVG export and checks the embedded link, visible placeholders, and export diagnostics. It remains pending native test capacity. No POC inputs were changed.

```text
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages svg_exports_only_admitted_embedded_image_proxies -- --exact
repo tools exec --light node -- <ticket>/svg-embedded-proxy-oracle.mjs <export-owner>/🧪️tests/🗂️pages/🔣️.json <generated-directory>/svg-embedded-proxies.svg
```

Set `SEMIO_EXPORT_PAGES` to an existing absolute output directory under this ticket’s generated directory to preserve the app export for the independent reader.
