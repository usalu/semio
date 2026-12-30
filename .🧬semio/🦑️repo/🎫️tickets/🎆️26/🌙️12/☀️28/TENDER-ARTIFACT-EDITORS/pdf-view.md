# Tender PDF attachment preview

The local PDF viewer provides page navigation, direct page selection, zoom, fit to width, 90° rotation, and a full-viewport dialog with Escape and focus restoration. The toolbar wraps on narrow screens. English and German controls expose their accessible names, current page and rendering status. Extracted selectable text is available beneath the canvas. PDF type, size and download guidance remain available when opening or rendering fails.

The renderer and worker load locally. Page or zoom changes cancel earlier work, and closing the attachment aborts active rendering and releases the renderer, observer and canvas. The viewer caps render requests at 4,096 physical pixels wide and 2× pixel density. The renderer applies the PDF size, page count and raster limits.

The neutral JSON test scenario drives Chromium through rapid navigation, zoom, rotation, an initial open failure, a page failure followed by recovery, expanded mode, keyboard navigation, and teardown. The PDF renderer integration test draws and extracts text from a generated two-page PDF. Both tests and strict TypeScript checking passed.

The real PDF rendered in Chromium at 1,200 px and 376 px with the Tender stylesheet, and its extracted first-page text matched the expected content. The checks verified that the toolbar fits and that requests stay on the loopback test server. Poppler independently identified both pages and rasterized them. The screenshots confirmed the expanded English layout and the compact German layout.
