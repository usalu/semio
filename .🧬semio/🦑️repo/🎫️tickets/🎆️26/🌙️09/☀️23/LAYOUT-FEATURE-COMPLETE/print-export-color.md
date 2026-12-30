# Layout print export color

Layout's PNG writer now declares sRGB with perceptual rendering intent and a standard fallback gamma of 0.45455. Both the single PNG download and each page written to a PNG ZIP use the same initializer. The other row encoder clients opt in independently. The color declaration comes before the pixel density and IDAT chunks. The declaration leaves the composed RGBA samples and their compressed bytes intact. [W3C PNG 3](https://www.w3.org/TR/2025/REC-png-3-20250624/#11sRGB)

| Surface | Working color and text | Print limitation |
| --- | --- | --- |
| PNG and PNG ZIP | Numeric RGBA8 samples, standard sRGB declaration, and square-pixel density in pHYs. Letterbox, clip, alpha and row compression use the existing painter. | The writer's declaration describes the composed working space. The image importer and generic source decode still need an ICC normalization step for profiled images. |
| SVG | Painted colors use CSS RGB and alpha. Shaped text is serialized as vector outlines. Direct admissible Original image embedding can retain the image container's profile for the recipient to interpret. | A card that re-encodes raster samples can lose that source profile. Text outlining preserves visible geometry while supplying no selectable text. |
| PDF | Vector fills use DeviceRGB. Ordinary images use DeviceRGB, Gray is used for transparency masks and supported grayscale JPEGs, and the canonical JFIF shortcut supplies explicit DCT ColorTransform. Shaped visible outlines and separate Unicode text preserve PDF copy for the tested documents. | The catalog contains no OutputIntents and the writer does not install ICCBased or calibrated defaults. Device output depends on the reader and print pipeline. The emitted PDF has no PDF/X or CMYK conformance claim. |

The linked image's `color_profile` and the document's `print_target` drive advisory preflight. JPEG direct embedding limits admission to verified canonical JFIF and excludes profile metadata and unsupported APP markers. Generic fallback still decodes samples without applying the source's ICC profile. The existing first-party pixels color module offers matrix and tone-curve conversion for RGB and gray profiles. Connecting it to a bounded retained Original profile read and converting before composition would address the source side. A print destination profile and PDF OutputIntent are separate authoring and serialization work. [Print color preflight](print-color-preflight.md) · [PDF 32000-1 color spaces](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=148) · [PDF 32000-1 output intents](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf#page=641)

## Verification

- Before the repair, the exact production Layout initializer and PNG writer emitted just IHDR, pHYs, IDAT and IEND. The independent chunk test rejected both missing chunks in `20261227T162853296Z-12376-q0gygi`.
- After the repair the same native initializer and writer produced standard gAMA and sRGB chunks with exact CRCs. The untagged control kept byte-identical density and IDAT payloads. Sharp independently converted and encoded the neutral fixture using an sRGB ICC profile. Sharp decoded the production PNG, untagged control and independent PNG to the same exact RGBA values, including alpha. Production resolution read as 300 dpi. An independent noisy 2048 × 2 reference matched all pixels across several IDAT chunks, while the actual writer observed its fixed append capacity. Native `20261227T163000822Z-15220-g11wo9`, Sharp `20261227T163004953Z-15423-hbrztp`.
- The existing PDF.js and XML/Sharp witness again passed the four bilingual NFC and NFD lines. PDF.js returned exact authored text including ß and compared visible paint with the prior rendering. Shape bounds agreed within one pixel across PDF and SVG. The mounted text fixture remains pending on a native Layout slot. Witness `20261227T162920003Z-13668-dcgyjr`. [Localized PDF and SVG text fidelity](localized-export-text.md)
- The new framework Rust case is mounted with the shared neutral fixture. End-to-end Layout and browser suites were deferred during the active sealed run. The isolated production writer test executed both neutral inputs.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
EDITOR='✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
ROWS='🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🧵️rows'
FIXTURE="$ROWS/🧪️tests/🧫️fixtures/srgb.json"
OUT="$TICKET/🗑️generated/png-print-color"

repo tools exec --light --language=en node -- "$TICKET/png-print-color-oracle.mjs" "$FIXTURE" "$OUT" --prepare
repo tools exec --light --language=en python3 -- "$TICKET/pdf-row-owner-probe.py" "$EDITOR" "$TICKET" "$TICKET/pdf-row-owner-probe.rs" "$OUT" --png-print-color
repo tools exec --light --language=en node -- "$TICKET/png-print-color-oracle.mjs" "$FIXTURE" "$OUT"
repo cargo --language=en --store=shared --configuration=prototype -- \
  test -p semio-framework-pixels-png --lib srgb_rows_declare_the_working_samples_and_preserve_density
```
