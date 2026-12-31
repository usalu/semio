@capability-staffage-world-outline
@oracle-shapely-staffage-world-outline
@comparison-ordered-json-v1
Feature: The land outline of the world map
  The hand-drawn outline puts known towns, capes and peninsulas on land and known seas, straits and bays in water, carries every climate station on land and is drawn in clean rings.

  THE REFERENCE is shapely (point in polygon, ring validity and ring intersection, 🐍️.py).

  @id-known-points
  @level-quick
  @mode-differential
  Scenario: Known places lie on the right side of the coast
    Given the known land and sea points of the fixture
    When each point is tested against the land rings and the lakes
    Then the verdicts equal those of shapely and the fixture

  @id-stations-on-land
  @level-quick
  @mode-differential
  Scenario: Every climate station stands on land
    Given the stations of the climate catalog
    When each station is tested against the land rings and the lakes
    Then no station lies in water

  @id-rings
  @level-quick
  @mode-differential
  Scenario: The rings are closed, simple and apart
    Given the land rings and the lakes of the world file
    When the rings are checked
    Then no ring crosses itself, no two rings meet, every lake lies in land, every point lies on the sheet with two decimals and the number of points is within the limits of the fixture
