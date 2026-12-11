@capability-staffage-thermal-legend
@oracle-d3-staffage-thermal-legend
@comparison-ordered-json-v1
Feature: Thermal view legend and values
  The thermal view paints solver values of the selected quantity and names quantity, unit, range, sign convention, conditions and assumptions.

  THE REFERENCE is d3 on the solved thermal field: d3-format writes the air temperature of the preset, d3-scale `scaleLinear` places the centre and the zero of a diverging scale, d3-array `sum` weights the merged regions by area times exposed fraction
  and `count` counts the painted shapes of the authored figure. The solver field is an input of the oracle, never its subject.

  @id-quantity-legends
  @level-quick
  @mode-differential
  Scenario: Every quantity is labelled with its unit, range, convention, conditions and assumptions
    Given a commuter at 1:100 in winter overcast conditions and each thermal quantity selected
    When the thermal view is drawn
    Then the legend names the quantity and unit, states the shared comparison range, the air temperature of 2.0 °C and at least two assumptions in both languages

  @id-painted-values
  @level-quick
  @mode-differential
  Scenario: Values are computed before colour
    Given the solved field of the commuter in winter overcast conditions
    When each quantity is drawn
    Then more than five region-bound fills carry exactly the solver value of their region, with the unit and the quantity of the legend

  @id-skin-and-coat
  @level-quick
  @mode-differential
  Scenario: The skin beneath the coat and the coat surface are different values
    Given the skin-temperature and the surface-temperature views
    When the coat fills are read
    Then the skin is more than 8 K warmer than the coat surface

  @id-merged-regions
  @level-quick
  @mode-differential
  Scenario: Merged regions at 1:500
    Given the 1:500 silhouette that lists several regions
    When the thermal view is drawn
    Then its value is the mean of those regions weighted by area times exposed fraction and the label says area-weighted

  @id-radiative-split
  @level-quick
  @mode-differential
  Scenario: The net radiative exchange is split by counterpart
    Given the net radiative flux view
    When the inspector label of the coat is read
    Then it names sky, ground and surroundings

  @id-range-conventions
  @level-quick
  @mode-differential
  Scenario: Absolute and comparative ranges are named as such in both languages
    Given the shared, fixed, auto and span ranges
    When the convention of each legend is read
    Then shared and fixed ranges state absolute values and auto and span ranges a comparative illustration

  @id-shared-and-auto
  @level-quick
  @mode-differential
  Scenario: Shared range
    Given a commuter and a parked car at 1:100 with the surface temperature selected
    When the shared and the auto ranges are drawn
    Then the shared range is minus 20 to 60 degrees Celsius for both assets and the auto range is labelled normalised, not comparable between figures and narrower

  @id-scale-centre
  @level-quick
  @mode-differential
  Scenario: The scale is centred on the air temperature or zero
    Given the surface-temperature and the sensible-heat-flux legends
    When the stops are placed on their range
    Then the air temperature of 2 degrees Celsius respectively zero sits at its normalised position, the stops run from 0 to 1 and the end colours differ
