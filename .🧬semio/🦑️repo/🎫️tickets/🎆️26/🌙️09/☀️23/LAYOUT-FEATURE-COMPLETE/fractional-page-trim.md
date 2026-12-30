# Fractional page trim in PDF, SVG, and PNG

Layout stores page dimensions in points. The export validator rounded valid dimensions up to an integer, making a 2.5 × 2.5 point page 3 × 3 points in PDF and SVG. The extra visible strip could include art outside the intended page. PNG correctly needed a 3 × 3 pixel allocation at 72 dpi, but sampled the entirety of the last pixel row and column, including pasteboard art.

The validator now passes through an accepted point dimension at its original precision. PDF uses that value for each page’s MediaBox and vertical projection. SVG uses it for the point dimensions and viewBox and clips painting to its viewport. PNG still allocates whole pixels. Vector paths, images, and card paint sample the region where the pixel overlaps the page. A bounded edge pass finishes each partially covered pixel against the same white paper used for the rest of the PNG, after compositing all artwork and groups.

The page fixture covers a fractional page with two overlapping fills and a bright red rectangle and image outside its right and bottom edges. A test drives PDF, SVG and PNG through the Layout export job. It verifies point dimensions in the PDF and SVG and exact opaque PNG values for the inside, edge and corner pixels.

The pinned compiler parsed the edited Rust files in `20261227T063335137Z-88143-ugvec3` and parsed the extended vector/image fixture in `20261227T063421919Z-90417-d1ubqz`. The independent reader uses Skia Canvas for clipped raster geometry, Sharp for PNG decoding, PDF.js for MediaBox, and Fast XML Parser for SVG geometry. It accepted matching reference files in `20261227T063426908Z-90695-4ft6o6` and rejected a PDF rounded to 3 points in `20261227T063322732Z-86981-doz8bp` and a PNG contaminated with red pasteboard paint in `20261227T063426883Z-90696-zs8hik`. The full Layout Rust integration test awaits native compiler capacity.

Set `SEMIO_EXPORT_PAGES` to an existing absolute output directory under this ticket’s generated directory and run:

```text
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-engine-export --features testkit --test pages fractional_page_trim_preserves_dimensions_and_clips_raster_paint -- --exact
repo tools exec --light node -- <ticket>/png-trim-oracle.mjs <export-owner>/🧪️tests/🗂️pages/🔣️.json <generated-directory>
```

Bleed and crop marks still need an explicit export extent beyond trim, corresponding PDF page boxes, and a selectable command contract. The fractional trim changes apply to the existing export modes.
