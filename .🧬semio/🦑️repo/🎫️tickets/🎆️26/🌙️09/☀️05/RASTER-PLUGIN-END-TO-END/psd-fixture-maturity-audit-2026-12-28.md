# PSD/PSB import fixture maturity — 2026-12-28

This is a codec candidate, not an available Raster or Pages import. Its managed real-dependency test has not run. Earlier standalone results used a value shim; the checked-in Python writer is an independent implementation of these fixtures, not a third-party PSD compatibility oracle. The ImageIO fixtures cover flattened RGB 8/16 and a damaged RGBA layer record, not real layered Photoshop interoperability.

| Fixture | Format / depth | Layer / composite compression | Covered source features |
| --- | --- | --- | --- |
| rgb8-raw-layers | PSD, RGB 8 | raw / raw | three layers; Unicode, hidden/opacity and blend; one clipped layer with disabled pixel mask |
| rgb8-rle-groups | PSD, RGB 8 | RLE / RLE | nested open/closed and empty groups, pass-through and overlay; group mask metadata |
| rgb16-zip-prediction | PSD, RGB 16 | ZIP prediction / ZIP prediction | two layers, unknown blend, resource IDs 1005 and 4321, unknown layer/global blocks |
| gray8-zip | PSD, grayscale 8 | ZIP / ZIP | grayscale and alpha layer |
| cmyk8-rle | PSD, CMYK 8 | RLE / RLE | CMYK-to-RGB without profile, documented notice |
| indexed8-transparent | PSD, indexed 8 | RLE / RLE | flattened palette and transparency resource, no layers |
| psb-rgb8-rle | PSB, RGB 8 | RLE / RLE | one layer |
| psb-rgb16-zip | PSB, RGB 16 | ZIP / RLE | one 16-bit layer; original RLE composite retained |
| psb-rgb16-zip-composite | PSB, RGB 16 | ZIP / ZIP | one 16-bit layer and three-plane compressed composite |

The old split-state test erroneously used the ZIP-layer/RLE-composite fixture and demanded compressed composite splitting. It now uses the new distinct PSB ZIP-composite fixture, without changing the prior PSB RLE fixture. Python zlib independently decoded all 144 composite bytes to the projection (20261228T111639139Z-59287-t0wint); AJV validated nine JSON projections (20261228T111647607Z-59560-emoqym), and 21 generated fixtures matched (20261228T111653861Z-59885-ms6on1). This validates fixture construction, not the uncompiled Rust parser.

Priority gaps before production import:

1. Obtain real layered PSD/PSB samples from an independently produced local library: nested pass-through/isolated groups with actual group-mask channel pixels, enabled and disabled layer masks, relative/real mask rectangles, clipping stacks, offsets, transparency, and mixed compression. The current group fixture has mask metadata but no mask plane. One raw-layer fixture has a disabled pixel mask and clipping flag; it does not prove rendered stacking semantics.
2. Prove 8/16-bit raw, RLE, ZIP and ZIP-prediction channels and composites against independent actual files, especially 16-bit prediction, PSB wide section lengths and large dimensions. Current PSB fixtures are tiny; no PSD/PSB 32-bit float or Lab import is supported. ImageIO checks do not prove layered ZIP compatibility.
3. Verify accurate losses and notices for adjustment/effect descriptors, unknown blend keys, unsupported features, color profiles and CMYK. Effects/adjustments and guides currently have self round-trips; unknown blocks are retained but no application bridge demonstrates faithful rasterization or loss reporting.
4. Before mounting the app bridge, execute the full real-dependency suite and complete retained input ownership, funded metadata, bounded RLE/ZIP checksum/conversion/retirement, cancellation and open/export transaction tests. The new byte-budgeted prediction and composite-copy helpers do not bound all stages. Keep PSD unavailable in the app and Pages until independent packed browser and real-file round trips pass.

No independently reproduced parser defect was established in this audit, so no parser behavior was changed. No browser, network download, Cargo request or frozen source edit was made.

## Independent composite reader

The optional [macOS ImageIO witness](site/psd-apple-oracle.ts) asks the installed `sips` reader to export the fixture's stored composite and uses Sharp to read the resulting PNG. Four RGB fixture composites matched all 312 samples in run `20261228T120943218Z-3833-umlgez`. The cases cover raw PSD, layered RLE PSD with a merged alpha channel, 8-bit RLE PSB and 16-bit RLE PSB. The last fixture has ZIP-compressed layer planes; the witness checks its RLE composite. ImageIO emitted premultiplied samples for the alpha fixture. Nearest-integer premultiplication of the projection matched its RGB samples and the alpha channel matched directly.

Additional exploratory runs `20261228T120800394Z-91761-jwnaes` and `20261228T120857445Z-98317-gshsqd` found that ImageIO declined the grayscale ZIP, RGB16 ZIP prediction and PSB ZIP-composite inputs. The indexed fixture's RGB values matched, and the resulting PNG had no transparency channel. ImageIO color conversion of the unprofiled CMYK fixture differed from the codec projection in 67 of 72 RGB samples. These results establish differences between readers for those inputs. The witness assesses the files and their stored composite projections. The real Rust codec and per-layer interoperability still await verification.
