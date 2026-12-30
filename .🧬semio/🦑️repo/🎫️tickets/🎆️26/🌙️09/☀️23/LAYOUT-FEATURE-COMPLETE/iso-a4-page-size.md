# ISO A4 page dimensions

Layout’s A4 preset now uses the ISO 216 trim size of 210 × 297 mm. At 72 points per inch and 25.4 mm per inch, the portrait document is 595.2755905511812 × 841.8897637795276 points. The Layout model owns the physical conversion. The page-format catalog, Blank example, first page of an empty document, first parent page of an empty document, and text-document import use that same geometry. The catalog also preserves fractional point values for its other ISO presets. Existing custom and Demo page dimensions are preserved. Add-page still copies the stored dimensions of its template. Selecting A4 explicitly sizes the page to the exact preset, retaining its orientation. [ISO 216](https://www.iso.org/standard/36631.html) · [PWG media sizes](https://ftp.pwg.org/pub/pwg/candidates/cs-pwgmsn20-20130328-5101.1.pdf)

The existing page-format fixture records expected ISO, ANSI and slide dimensions. The added checks cover selecting A4 in both orientations, applying it twice, authoring the first page of an empty document, and producing the ISO A4 PDF and SVG directly from the authored Blank example. The exact A4 raster allocates 2,481 × 3,508 pixels at 300 dpi and 4,961 × 7,016 at 600 dpi.

The pinned Rust compiler parsed the edited sources and compiled the actual Layout page-size module independently. A decimal arithmetic witness checked the format and the whole-pixel raster dimensions in `20261227T070131162Z-81130-1l174h`. PDF.js and Fast XML Parser accepted fixtures with the exact Blank point dimensions in `20261227T070212256Z-83985-ah6g40`. They separately rejected the previous integer dimensions in PDF (`20261227T070212208Z-83984-k64l1k`) and SVG (`20261227T070233092Z-84818-2m30we`). These reader checks used deliberately assembled witness files. The Rust application integration tests remain pending native compiler availability. The sealed POC’s integer Blank source and existing proof were verified unchanged in `20261227T070227023Z-84593-6mz8mi`.

Set `SEMIO_EXPORT_PAGES` to an existing absolute output directory under this ticket’s generated directory to collect the actual A4 export files for the independent check.

```text
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-commands formats_and_orientations_follow_the_shared_fixture
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor adding_the_first_page_uses_iso_a4
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages blank_a4_exports_at_the_iso_physical_size -- --exact
repo tools exec --light node -- <ticket>/iso-a4-oracle.mjs <page-format-fixture> <generated-directory>
```
