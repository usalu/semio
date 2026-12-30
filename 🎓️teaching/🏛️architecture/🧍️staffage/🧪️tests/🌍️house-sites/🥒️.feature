@capability-staffage-house-sites
@oracle-shapely-staffage-house-sites
@comparison-ordered-json-v1
Feature: European house sites

  @id-site-catalog
  @level-quick
  @mode-differential
  Scenario: Every catalog house has an individually authored site and a six-layer native palette
    Given the house catalog and the authored site register
    When the site register is validated using its JSON Schema
    Then each catalog house has one unique site with a complete palette

  @id-site-bearing
  @level-quick
  @mode-differential
  Scenario: Orient a model view on true north
    Given the house catalog and the authored site register
    When the model view vector is calculated from the true site bearings
    Then the vector matches the documented model opening axis

  @id-site-relief
  @level-quick
  @mode-differential
  Scenario: Every regional relief dataset matches the coordinates and principal sightline of its house
    Given the design site catalogue and the sampled European DEM grid
    When each ring is checked against the authored site and the relief schema
    Then every house has sixteen ordered bearings, six ascending ranges and its own valid elevations and missing samples
