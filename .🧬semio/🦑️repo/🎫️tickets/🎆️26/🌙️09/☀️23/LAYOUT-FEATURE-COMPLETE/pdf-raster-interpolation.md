# PDF raster interpolation

The live Layout PDF writer emitted the color image XObject and its grayscale opacity soft mask with interpolation disabled by the PDF default. A low-resolution raster expanded across a page could have jagged edges and hard transparency transitions in PDF while the same SVG used smooth image sampling and Layout's PNG path used bilinear RGBA sampling. The PDF dictionaries now explicitly request interpolation on both the image and the mask. Placement, stored pixels and sample count are preserved. [Adobe PDF Reference, Image Interpolation](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/pdfreference1.7old.pdf#page=346).

The neutral fixture enlarges a 2 × 2 RGBA source to a 32 × 32 point placement. Its top row transitions from red to blue. Its bottom row transitions from transparent to opaque black over white. The independent witness assembles a small PDF using the production writer's exact dictionary templates, renders the result with Poppler, rasterizes an SVG reference with Sharp, and builds a reference PNG with Skia. The fixture checks for gradual color and alpha transitions. The PDF specification leaves the exact interpolation algorithm to each renderer, so this check does not assert identical device pixel values across readers.

| Proof | Color levels | Opacity levels | Repo run |
| --- | ---: | ---: | --- |
| SVG reference | 14 | 14 | `20261227T081522621Z-54395-h63npb` |
| PNG reference | 14 | 14 | `20261227T081522621Z-54395-h63npb` |
| PDF with both flags | 16 | 14 | `20261227T081522621Z-54395-h63npb` |
| PDF with both flags removed | 0 | | `20261227T081530655Z-55546-7bzv9z` |
| PDF with opacity flag removed | 14 | 0 | `20261227T081530505Z-55548-z6dsc9` |

Before the source change, Poppler read the first color probe as fully red and Sharp read an intermediate red-blue sample. That failed comparison is recorded in `20261227T081419282Z-51991-1fknpf`. The opacity exclusion then demonstrated separately that color interpolation alone leaves blocky opacity. The reader-native canvas path crashed while drawing the PDF image, so Poppler was used for PDF rendering.

The existing native `pdf_export_prints_proxy_png_pixels` test now takes its samples from this fixture and verifies both interpolation dictionaries with the same RGB and alpha stream payloads. Pinned compiler syntax checks passed (`20261227T081637380Z-59976-11lcrs`). The full native export suite was not run and the frozen POC cut was untouched.

Run the independent proof from the repository root with the ticket and Layout export directories bound to `TICKET` and `EXPORT`.

```sh
repo tools exec --light node -- "$TICKET/pdf-raster-interpolation-oracle.mjs" "$EXPORT/📕️pdf-png-and-package-encoding/🦀️.rs" "$EXPORT/📕️pdf-png-and-package-encoding/🧪️raster-sampling/🔣️.json"
```
