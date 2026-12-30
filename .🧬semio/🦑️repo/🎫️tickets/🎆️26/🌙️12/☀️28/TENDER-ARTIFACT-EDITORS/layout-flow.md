# Layout text flow and page rebuilding

The Layout engine uses the inset as a local rectangle. A zero width and height left no space for text in earlier exports. The regression test reproduced an overset title through the native Layout reader and TextFlowCursor. Ordinary text frames, commercial tables, continuation frames and illustration captions now receive full content rectangles. The test verifies usable regions and A4 margins across multiple pages.

## Updating a retained document

On import, retain the original Layout. Open History after editing.

- **Refresh Layout text and totals** keeps compatible frames, page placement and unchanged styled stories. Tender estimates the lines that fit in each linked frame using its clipped inset, columns and gutter. If a story appears to overflow, review its ID, final page and estimated excess lines. Either keep those frames for manual adjustment or choose **Rebuild Layout pages**.
- **Rebuild Layout pages** creates a new Tender A4 design with a page preview. Confirm the page count, totals and graphics before downloading. This action uses the current bill with the original document language. It replaces custom styling, page geometry and other design objects. The retained original stays unchanged. Use this option for changed row structure, expanded descriptions or previously exported empty content rectangles.
- Position graphics follow stable item IDs even if rows move. Original raster bytes and preview proxies remain separate where needed. A missing referenced item or an ambiguous image name prevents regeneration. Use the normal Export workflow to choose different illustrations. Rebuilding also refuses changes to commercial warnings.

## Evidence

- TypeScript checked the application and all three focused test files. The flow, fit and print tests exercise real Layout flow geometry, language-neutral samples, Three.js bounds, Sharp image checks, and the OpenType advances of the same MapLabelSans font registered by Layout. All 221 Unicode mappings fit within the chosen single-glyph width estimates at 12 pt.
- Chrome edited a retained Layout, refreshed moved frames, checked an oversized description, previewed a new page grid and verified the downloaded text and recalculated totals. Firefox and system WebKit independently generated a six-page Layout after expanding a description. Both probes checked the warning, preview, output text and nonempty content rectangles.
- These checks exercise geometry and estimates. The final shaped line breaks in Layout depend on the font set, kerning, styles, wrapping objects and script. The estimates use the Tender grid and cannot certify arbitrary typography, complete font coverage or installed desktop rendering. The source document must be a supported Tender Layout.
