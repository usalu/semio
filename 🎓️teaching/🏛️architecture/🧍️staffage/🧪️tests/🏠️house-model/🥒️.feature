@capability-staffage-house-model
@oracle-shapely-staffage-house-model
@comparison-ordered-json-v1
Feature: The 3D body of a house agrees with its layout
  The model rules compare the layout of a house with the solids of its 1:50 and 1:100 bodies and reports the codes house-model-opening, house-model-wall, house-model-floor,
  house-model-ceiling, house-model-stair, house-model-guard, house-model-support and house-model-drawing with the scale and an English and German message that names the id, the place and the
  measured number.
  Roofs and wall tops are judged as well: a horizontal body top at least 0.6 m wide whose edge lies at most 1.0 m above or below walkable ground or another walkable surface beside it
  is walkable unless a guard of at least 1.0 m above that ground stands between; its other edges with a drop over 1.0 m need a guard. Loose furniture of the layout is not stepped onto.

  THE REFERENCE is shapely (GEOS) with numpy and scipy. It builds the boxes of the vectors of `🧫️fixtures/🏠️house-model/🔣️.json` itself and restates every rule over their sections and footprints.

  @id-vector-verdicts
  @level-quick
  @mode-differential
  Scenario: A small house and its broken twins are judged alike
    Given a two-storey house of boxes and one vector per defect
    When the owned rays and walker, or shapely, judge each vector
    Then both report exactly the codes of the vector

  @id-code-vocabulary
  @level-quick
  @mode-differential
  Scenario: Every model code is exercised by a vector
    Given the vectors of the model fixture
    When the codes of all vectors are united and compared with the codes of the owned rules
    Then they are the same eight codes

  @id-catalog-houses
  @level-long
  @mode-differential
  Scenario: Every published house stands up to the model rules
    Given the houses of the catalog
    When the model rules judge the 1:50 and 1:100 bodies of each house against its layout
    Then every house of the catalog folder is judged and none has a finding
