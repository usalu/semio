@capability-staffage-house-layout
@oracle-shapely-staffage-house-layout
@comparison-ordered-json-v1
Feature: A house states its floor plans as a layout that the validator can judge
  Every storey of the building block carries a `layout` (rooms with use, outline and printed area; doors, passages, sliding doors and windows; furniture) and the building carries its `stairs`.
  The semantic validator reports the codes house-layout-required, house-layout-reference, house-room-area, house-room-overlap, house-room-size, house-room-unreachable, house-room-through,
  house-bathroom-access, house-room-daylight, house-opening-position, house-door-width, house-door-swing, house-fixture-room, house-fixture-clearance, house-stair, house-circulation-share and
  house-layout-drawing with a path and an English and German message that names the room or opening and the measured number.

  THE REFERENCE is shapely (GEOS) with python-jsonschema. It applies the patches of the vectors of `🧫️fixtures/🏠️house-layout/🔣️.json` with its own code, judges the building block against the
  schema and measures the rooms with its own geometry and its own walk through the openings: areas, widest inscribed circles, overlaps, the rooms reached from outside with and without crossing
  a private room, the glazing of every daylight zone, the circulation share and the sweep of every door leaf.

  @id-vector-verdicts
  @level-quick
  @mode-differential
  Scenario: A vector is judged alike by every validator
    Given a good two-storey house with the patch of every vector applied
    When python-jsonschema, or ajv and the owned layout rules, judge each building block
    Then both schema validators give the verdict of the vector and the owned rules report exactly its codes

  @id-code-vocabulary
  @level-quick
  @mode-differential
  Scenario: Every layout code is exercised by a vector
    Given the vectors of the layout fixture
    When the codes of all vectors are united and compared with the codes of the owned rules
    Then they are the same seventeen codes

  @id-measures
  @level-quick
  @mode-differential
  Scenario: The measured numbers agree with a geometry library
    Given every vector of the layout fixture whose building block conforms to the schema
    When shapely, or the owned geometry, measure rooms, overlaps, reachability, daylight, circulation and door sweeps
    Then both give the same numbers
