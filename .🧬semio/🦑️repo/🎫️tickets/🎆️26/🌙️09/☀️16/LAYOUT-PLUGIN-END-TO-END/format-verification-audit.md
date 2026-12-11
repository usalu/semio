# Layout Export Format Verification Audit

Read-only source audit, 2026-12-09. No tests were run in this audit; existing assertions are not a current pass result.

## Declared surface

The artifact registration at ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🦀️.rs declares composer routes for SVG 1.1, PNG 1.2, PDF 1.7, STEP AP214 and IDML 8.0. The export engine also has package ZIP encoding. The plugin AGENTS document describes PDF, SVG and PNG, so it is narrower than the registration.

## Existing verification routes

- The @semio-tech/layout-js project test target routes to the TypeScript package behavior suite. ✏️s/🔌️plugins/📏️layout/🧪️tests/🔬️typescript-package-commands/behavior.test.ts registers format and encoding checks, including runLayoutPdfStreamTests, STEP geometry, IDML text/overrides and PDF paths. Confirm exact current routing via repo test-file dry-run before scheduling.
- The Rust package router at ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/📦️packages/🦀️rust/📜️script.ts includes semio-s-artifact-layout-layout-engine-export-unit-tests. Its export/🧪️tests/🔬️unit/🦀️.rs includes headless format jobs, fidelity jobs, PDF structure and dispatch/cancellation laws. Use repo test-file or the owned package target.
- Ticket browser probes browser-react-journey.mjs, browser-output-paths.mjs, browser-react-viewer-fidelity.mjs and browser-large-sheet.mjs are existing entry points. SVG/PNG browser measurements are already reported by the parent task; this audit did not execute them or establish PDF/STEP/IDML browser coverage.

## Format evidence and gaps

- PDF: native export/🧪️tests/📦️formats/🦀️.rs emits a batch PDF and checks Unicode via the repository PDF reader and Layout import; another test compares PDF/IDML text origins. export/📕️pdf-png-and-package-encoding/🧪️tests/run.ts uses PDF.js on a minimal witness document to observe Unicode CMaps and marked content, sharp for raster planes, and iconv-lite for font-family bytes. The PDF path oracle also uses PDF.js. These independent component witnesses are not by themselves a PDF.js rendering of the full browser-exported PDF; use PDF.js on the actual download for page size, text and pixels.
- STEP: native format job asserts MIME, filename, ISO-10303-21 header and entity names including MANIFOLD_SOLID_BREP, POLYLINE and TEXT_LITERAL_WITH_EXTENT. The portable geometry oracle uses three.js for frame/background geometry; it is not an independent STEP parser. Full emitted-file acceptance and geometry remain to be checked with an independent STEP reader.
- IDML: native real batch job verifies MIME and round-trips page count, parent, overrides and stories through the repository importer. The independent fast-xml-parser oracle covers text and overrides, but does not demonstrate a full IDML package opens in InDesign. Use fflate on emitted package and fast-xml-parser on each XML entry to check archive membership, references, page bounds and story text; an external IDML consumer would provide stronger compatibility evidence.
- Package: export/📕️pdf-png-and-package-encoding/📦️zip/🧪️tests/oracle.mjs unzips actual package bytes with fflate, independently checks CRC-32, and validates schema with Ajv. runLayoutPdfStreamTests invokes it. Check downloaded archive as well as that component-level witness.
- Preflight: ✏️editor/📌️panels/🚦️preflight/🧪️tests/🔬️unit/🦀️.rs tests issue codes for out-of-bounds, missing/modified/low-resolution assets, empty image, missing story, small text, missing font, overset, RGB print and a size/timing bound; it also renders the panel. Validate issue visibility, focus and response to repair in the live browser to establish UI behavior.

The plugin oracle manifest explicitly declines a third-party oracle for semio-native document envelopes. This does not substitute for external readers of the interchange formats. Paths above after ✏️editor are relative to ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/.
