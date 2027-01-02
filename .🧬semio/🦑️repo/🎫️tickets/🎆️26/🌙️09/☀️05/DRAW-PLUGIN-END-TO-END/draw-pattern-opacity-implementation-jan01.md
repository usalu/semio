# Draw pattern opacity release evidence

Draw now stores independent optional opacity for patterned fills and strokes. Values are finite and between zero and one. Omission represents full paint opacity. Changing the opacity to one in the inspector removes the override. Texture identity and intrinsic image alpha are preserved. Browser Canvas2D, native GPU scene paint, paid raster sampling, SQLite, neutral vector projection, clipboard serialization, and SVG/PDF/EPS codecs carry the value. EPS flattens fractional opacity with a fidelity notice. The signed English and German journey exercises the real inspector fields, undo, save, and SVG export.

## Verification

| Check | Result | Receipt |
| --- | --- | --- |
| SVG round trip with Sharp | Exact pixel match, including intrinsic alpha and element/group opacity | `20270101T065047478Z-95233-daf692` |
| SVG import | 110 cases | `20270101T064233214Z-49343-38tczt` |
| Browser Canvas2D paint | 21 cases | `20270101T064352191Z-41583-iowbbd` |
| SQLite Binary64 fill and stroke | 16 assertions, including absence, zero, and one | `20270101T064543153Z-85819-gknbth` |
| Shared neutral vector projection | Explicit 0.25, zero and absence retained | `20270101T064558877Z-6558-qj0it8` |
| Shared paint mutation | 35 assertions, including zero and out-of-range localized rejection | `20270101T065337004Z-23031-7n4juj` |
| PDF with PDF.js and Sharp | Intrinsic soft mask with independently faded fill and stroke, also across reused tiles | `20270101T064836643Z-16544-k60vt5` |
| EPS with independent interpreter | Flattened opaque tile with fractional pattern opacity | `20270101T064836628Z-16545-8tjyun` |
| Rust syntax coverage of added field | 57 constructors and matches across 33 files | `20270101T064829871Z-8365-b3d1aw` |
| Signed journey syntax | Node syntax check passed | `20270101T064740724Z-43192-v688rp` |
| Release source policy | Six tests passed | `20270101T065920024Z-85928-ih5y41` |

The Sharp SVG check builds the export scene from imported paths inside the harness. It does not replace the real editor journey or native compilation. Native unit cases are present and awaiting a native build. Detailed notes are in [codecs](pattern-opacity-codec-export-jan01.md), [renderer](pattern-opacity-renderer.md), [SQLite](pattern-opacity-sqlite.md), and [neutral vector](vector-pattern-opacity.md).

The separate [embedded child asset integrity check](asset-hash-preview-integrity.md) validates borrowed image bytes in bounded native work. It does not establish verification for ordinary mounted pickers, replayed mutations, or browser asset payloads.

## Release gate

The native and Vite runs were alive and awaiting local memory admission at 06:59 UTC. Staging, signed acceptance, and Pages promotion remain chained to successful producer receipts. The Pages checkout still has the earlier preview. No commit or push was performed.

| Stage | Receipt |
| --- | --- |
| Native description | `20270101T044759288Z-88651-wbs5j1` |
| Vite release | `20270101T044802641Z-88793-wvlbvq` |
| Candidate staging | `20270101T044815373Z-89545-924zn6` |
| Browser acceptance | `20270101T061747913Z-91880-mhxpou` |
| Pages promotion | `20270101T061756889Z-4386-i8zt8y` |

The Draw writer initially exceeded its host-test source ceiling. Extracted the PDF writer and shared writer support into independent compile units and kept the existing writer entry point. The full Draw scope checked 1,024 sources with zero overages (`20270101T065648460Z-80422-s9v0jp`). Native compilation and Cargo locked resolution remain pending. The conditional geometry warning no longer prints from library code. The refusal counter remains available.

The 16-bit PNG fixture now checks both Draw decoders against exact normalized sample values and allows Sharp’s one-unit quantization difference for that fixture only. Independent zlib extraction of the source samples supports the expected values. The full picture suite passed 39 cases with 2,968 assertions (`20270101T065425208Z-87831-vp3i4x`). The new native test has not run. See [the PNG investigation](png16-oracle-normalization.md).

The native embedded admission now uses a shared, allocation-free cursor that verifies the real source in 256-byte steps. Its direct native test includes both a late mismatch and a source-owner swap. Retained native image import and replay now also invoke the cursor before cloning and commit, tied to the exact mutation owner and paid by the host. Native replay tests have been authored and are awaiting execution. Ordinary-mounted snapshot admission and the TypeScript scene path still require integration. The [mounted asset audit](mounted-pattern-asset-integrity.md) documents how claim-based original-byte interning and scene reuse can currently bypass a naïve decoder-only check.
