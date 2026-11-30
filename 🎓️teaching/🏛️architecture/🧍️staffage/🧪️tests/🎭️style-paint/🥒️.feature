@capability-staffage-depiction
Feature: A style paints the shapes of a rendition as plain path items
  A style document names one paint per style: a fill (flat, wash, tone, bands, halftone), an outline texture (uniform, brush, pencil, glow) and a light azimuth.
  Every item is a plain path, so SVG, PDF, PNG and MP4 frames and the viewer draw it unchanged. Every random choice is seeded from asset, style, shape and viewpoint.
  The vectors are in 🧫️fixtures/🎭️style-paint/🔣️.json; shapely, an independent FNV-1a and mulberry32 and the MuPDF rasteriser are the third-party checks.

  Scenario: Flat fill
    Given a 20 mm square with the swatch red under a flat paint
    Then one item "shape:block" in the colour of the swatch is drawn

  Scenario: Wash
    Given a wash of 3 layers, opacity 0.4, offset 0.3 mm and edge darkening 0.4
    Then three translucent copies are drawn, each shifted by at most 0.3 mm, and one edge stroke darkened to #811725

  Scenario: Screentone
    Given a tone paint on the grey swatch #c8c8c8 between paper #ffffff and ink #000000
    Then the dots are inside the square (shapely), their union covers 42.3 % of it within 12 %, and the rendered pixels average the luminance of the swatch
    And a swatch of ink is spot black and a swatch of paper is plain paper

  Scenario: Bands
    Given three bands towards the shadow side of a light at 135 degrees
    Then band k is the square clipped by the half-plane at k thirds along the shadow, with the areas shapely computes, in colours #d7263d, #ac1f31 and #811725

  Scenario: Halftone with misregistration
    Given a misregistration of 1 mm
    Then the colour plate is the square shifted 1 mm along the shadow direction, and every dot of #6c131f lies inside it on the shadow side

  Scenario Outline: Outline textures
    Given the outline texture <texture> on a pen of 0.25 mm
    Then the strokes are <strokes>

    Examples:
      | texture | strokes                                                                  |
      | uniform | one round stroke of 0.25 mm                                              |
      | brush   | one round stroke of 0.625 mm (factor 2.5)                                |
      | glow    | three strokes of 6, 3 and 1 pens at opacity 0.12, 0.3 and 1             |
      | pencil  | two passes of broken stretches of 0.125 mm, opacity 0.75, near the line |

  Scenario: Determinism
    Given the same shape, style and viewpoint twice
    Then the items are bit-identical, and another shape id or viewpoint gives another jitter
    And the seeded streams equal an independent FNV-1a and mulberry32

  Scenario: Palette
    Then every colour is a swatch, the ink, the paper or a documented variant

  Scenario: Refusals
    Given a state of a styled rendition
    Then the thermal, forces and moments views, a different style and a scale outside the valid range are refused with a bilingual style error
