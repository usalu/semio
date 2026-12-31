@capability-staffage-depiction
@oracle-shapely-staffage-style-paint
@comparison-ordered-json-v1
Feature: A style paints the shapes of a rendition as plain path items
  A style document names one paint per style: a fill (flat, wash, tone, bands, halftone), an outline texture (uniform, brush, pencil, glow) and a light azimuth.
  Every item is a plain path, so SVG, PDF, PNG and MP4 frames and the viewer draw it unchanged; a screentone is a path whose fill is a dot screen, drawn by one pattern in SVG and one tiling pattern in PDF. Every random choice is seeded from asset, style, shape and viewpoint.
  The vectors are in 🧫️fixtures/🎭️style-paint/🔣️.json; shapely (band areas and the containment and coverage of the dots), an independent FNV-1a and mulberry32 and the MuPDF rasteriser are the third-party checks; the oracle answers with shapely, its own seeded streams and luminance and the vectors, the subject with the owned paint.

  @id-seeded-streams
  @level-quick
  @mode-differential
  Scenario: Every random choice is seeded
    Given the seeds of asset, style, shape and viewpoint
    Then the streams equal an independent FNV-1a and mulberry32

  @id-flat-wash
  @level-quick
  @mode-differential
  Scenario: Flat fill, wash, untreated swatches and line views
    Given a 20 mm square with the swatch red under a flat paint and a wash of 3 layers, opacity 0.4, offset 0.3 mm and edge darkening 0.4
    Then one item "shape:block" in the colour of the swatch is drawn for a flat paint, three translucent copies shifted by at most 0.3 mm and one edge stroke darkened to #811725 for a wash, the same item for an untreated swatch, only the paper in a line view, and a swatch the style does not have is refused with a bilingual style error, bit-identically across runs

  @id-screentone
  @level-quick
  @mode-differential
  Scenario: Screentone
    Given a tone paint on the grey swatch #c8c8c8 between paper #ffffff and ink #000000
    Then the dots are inside the square (shapely), their union covers 42.3 % of it within 12 %, and the rendered pixels average the luminance of the swatch
    And a swatch of ink is spot black and a swatch of paper is plain paper

  @id-screentone-site
  @level-quick
  @mode-differential
  Scenario: A site-sized screentone stays cheap
    Given a tone paint of 0.3 mm spacing on a lawn of 640 mm x 560 mm of paper with a pond, about four million dots, and a small copy of the same kind of outline
    Then the dots are one screen of whole lattice cells plus the dots at the edge that shrink to fit, never more than three items and a bounded path, SVG and PDF, with exactly the dot count shapely finds
    And on the small copy every dot is where the brute-force grid puts it with the same radius, and librsvg draws the SVG of the screen as the explicit dots within the pixel floor of the raster (the dots shifted by half a pixel in both axes), while the PDF is compared with an independent reference: pikepdf reads our tiling pattern (matrix, BBox, steps, 64 discs) and it equals the lattice numbers within 1e-6 px/mm, and PDFium draws our PDF and a pikepdf-written reference tiling pattern of the same shape, cell, matrix and discs to within one 8-bit level in the mean and in every square millimetre, aligned to whole pixels and not; PDFium against explicit dots is not asserted, because PDFium snaps every tile to whole pixels (measured 0.0103 aligned and 0.0271 unaligned in worst-block linear luminance, report round 4)

  @id-bands
  @level-quick
  @mode-differential
  Scenario: Bands
    Given three bands towards the shadow side of a light at 135 degrees
    Then band k is the square clipped by the half-plane at k thirds along the shadow, with the areas shapely computes, in colours #d7263d, #ac1f31 and #811725

  @id-halftone
  @level-quick
  @mode-differential
  Scenario: Halftone with misregistration
    Given a misregistration of 1 mm
    Then the colour plate is the square shifted 1 mm along the shadow direction, and every dot of #6c131f lies inside it on the shadow side

  @id-outlines
  @level-quick
  @mode-differential
  Scenario: Outline textures and roles
    Given the outline textures uniform, brush, glow and pencil on a pen of 0.25 mm and the roles of the style
    Then the strokes are one round stroke of the pen, one of 2.5 times the pen, three strokes of 6, 3 and 1 pens at opacity 0.12, 0.3 and 1, and two passes of 0.5 pens at opacity 0.75, and a role left out has no key line in the solid views, while an unfilled body, a line itself, is always drawn

  @id-palette-raster
  @level-quick
  @mode-differential
  Scenario: Palette and raster
    Given every paint on every swatch, and a flat square rasterised by MuPDF
    Then every colour is a swatch, the ink, the paper or a documented variant, and the painted area is the area of the square

  @id-style-through-depict
  @level-quick
  @mode-differential
  Scenario: A style through evaluate and depict, and refusals
    Given a state of a styled rendition
    Then the swatches are drawn on the paper of the style, and the thermal, forces and moments views, a different style and a scale outside the valid range are refused with a bilingual style error
