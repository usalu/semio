@capability-bim-1-infer
@oracle-bim-1-shapely-geometry
@comparison-floating-point-v1
Feature: Take off the length, the balusters and the infill of every railing and audit them with shapely
  `s.bim.model@1` stores a railing as a path, a height, a post spacing, a rail and a post profile, optional balusters and an infill (none, glass or panel with a thickness). The take-off
  (`🧮️quantities`) derives the length of the path, the height, the number of balusters and the area of one side of the infill, which it reads from the solid (`🧊️element-solids`): the
  volume of the infill part over the thickness of the infill. The posts stand on every vertex and at equal subdivisions of every bay, the balusters strictly inside every bay, and the
  infill fills every bay between the posts, from a foot above the base to the underside of the rail; while the rail sits at or below the base nothing stands, so there are no balusters and
  no infill. A railing of fewer than two distinct points, of no height or of an unusable profile has no solid and no row. The oracle is `🐍️.py` in this directory. It reproduces the table
  from the committed snapshot: `shapely` 2 (GEOS) measures the `LineString` of the path and interpolates the posts, the balusters and the infill slabs of every bay, and the committed
  expectation is written by that file, never by hand. The volumes and bounds of the same railings are audited by `../📦️infer-bim-1-solids-rest`.

  @id-railings-takeoff
  @level-quick
  @mode-differential
  Scenario: Straight, L and U railings, vertex posts only, balusters, glass and panel infill, a low rail and a single point resolve to their lengths, baluster counts and infill areas
    Given the committed railing case shared://💡️inferences/🧊️element-solids/🛤️railings-posts/🔣️.json
    When the take-off of its railings is inferred
    Then every railing's row equals the table shared://💡️inferences/🚧️railings/🔣️.json
