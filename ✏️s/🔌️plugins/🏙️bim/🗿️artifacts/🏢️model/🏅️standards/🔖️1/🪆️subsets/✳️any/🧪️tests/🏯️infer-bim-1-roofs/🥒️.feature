@capability-bim-1-infer
@oracle-bim-1-shapely-geometry
@comparison-floating-point-v1
Feature: Take off the eave outline, the thickness, the upper surface and the volume of every planar roof and audit them with shapely
  `s.bim.model@1` stores a roof as a footprint loop, an overhang, a shape (flat, shed, gable, hip or mansard with its pitches), a base offset and a roof type whose layers stack downward.
  The take-off (`🧮️quantities`) derives the eave outline (the footprint grown by the overhang with a mitre of at most four overhangs), its area and its perimeter, the width (the sum of
  the layer thicknesses), the area of the upper surface of the first layer and the net volume of the solid (`🧊️element-solids`). Every plane of a shed, gable or hip roof has the pitch
  of the shape, so its upper surface is the eave area over `cos(pitch)`; a flat roof and every roof that falls back to a flat one (an invalid pitch) keep the eave area; a mansard has
  two pitches and publishes no upper surface here. A roof whose type is unknown or has no layers, or whose footprint is no simple polygon, has no solid and no row; roofs with an arc in
  their footprint are measured by the solids oracle. The oracle is `🐍️.py` in this directory. It reproduces the table from the committed snapshot: `shapely` 2 (GEOS) grows the
  footprint with a mitred `buffer` and measures `Polygon.area` and `Polygon.length`, the sibling oracle `../📦️infer-bim-1-solids-rest` gives the volume (its collapse depth is the
  latest node of the independent `py_straight_skeleton` library), and the committed expectation is written by that file, never by hand.

  @id-roofs-takeoff
  @level-quick
  @mode-differential
  Scenario: Flat, shed, gable, hip and mansard roofs, with and without overhang and on convex and concave footprints, resolve to their eave areas, thicknesses, upper surfaces and volumes
    Given the committed roof case shared://💡️inferences/🧊️element-solids/🏔️roofs-shapes/🔣️.json
    When the take-off of its roofs is inferred
    Then every roof's row equals the table shared://💡️inferences/🏯️roofs/🔣️.json
