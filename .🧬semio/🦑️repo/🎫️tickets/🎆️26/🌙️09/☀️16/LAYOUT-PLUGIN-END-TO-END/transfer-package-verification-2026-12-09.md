# Layout Transfer and Package Browser Verification

2026-12-09. The React Layout host at 127.0.0.1:6079 used the Demo example, with page 1 addressed. Run the existing journey with SEMIO_LAYOUT_TRANSFER_COVERAGE=1 to reproduce the STEP, IDML and PDF download checks; SEMIO_LAYOUT_PACKAGE_COVERAGE=1 exercises the package and preflight paths. Both use a real browser command palette and save downloads under the ticket generated folder.

## Transfer

- STEP: 10,404 bytes, AP214 Part 21 envelope, 244 unique entity IDs, three polylines including frame-1, two text annotations including Hello layout. The independent steputils Part 21 reader also accepted the downloaded file and found all three polylines and both annotations, including the authored frame and text.
- IDML: 8,746 bytes; fflate unzipped it and JSDOM parsed and resolved five design-map references, two editable pages, one story containing Hello layout, styles and graphics. No InDesign acceptance was performed.
- PDF: 103,126 bytes, delivered in 55.5 seconds in this loaded run. PDF.js parsed two 400 × 500 pages and recovered Hello layout. The separate transfer-pdf-pixels.mjs PDF.js rendering oracle found 3,637 nonwhite pixels on page 1, with component values from 0 to 255. This is a smoke test, not full fidelity measurement.
- Following export, reopening Artifact republished the original two page IDs and three frame IDs. The probe now waits for asynchronous republishing rather than asserting immediately.

## Package and preflight

The Demo package command delivered a 3,102-byte ZIP. fflate opened document.json, preflight-report.json and package-manifest.json; the document includes two pages and the story, and the missing link is explicitly recorded in the report and manifest. This demo intentionally has no available original linked asset; it does not prove custody of real asset bytes. See layout-package-linked-assets.md for the source-backed package gap.

The preflight panel visibly listed asset.missing and image.empty_frame for frame-image-1. Clicking the missing-asset issue changed 7,650 Blueprint canvas pixels and visibly framed the missing image. A separate attempted assertion that the Artifact tree row becomes aria-selected timed out after 45 seconds; the screenshot showed the focused image with an orange outline. Tree selection synchronization is not established by this witness. Repair remains unproven: Delete after the package command did not clear the issue within 45 seconds, and a subsequent explicit Delete Selection palette probe could not find a matching visible command. These attempts do not establish whether the underlying repair path is broken.

## Test routing

The remote-only repo test-file request for the TypeScript package behavior suite failed before dispatch because captured test configuration refused an unrelated @tailwindcss/vite import. The formats Rust source could not be resolved as a Cargo test target by repo test-file. Neither failure is a test result for Layout.
