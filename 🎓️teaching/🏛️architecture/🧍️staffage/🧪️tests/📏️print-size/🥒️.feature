@capability-staffage-units
@oracle-d3-staffage-print-size
@comparison-ordered-json-v1
Feature: Model lengths become paper millimetres at every drawing scale
  A drawing scale 1:d maps one model metre to 1000 / d paper millimetres, so a 1.80 m person measures 3.6, 9, 18 and 36 mm at 1:500, 1:200,
  1:100 and 1:50 and 90 mm at 1:20. Pens, hatches and detail belong to the representation authored for each scale, never to the units module.
  Forces, pressures, moments, powers, flux densities and temperatures are written with the prefix that keeps the number below 1000 (3 significant
  digits, decimal comma in German).

  THE REFERENCE is d3: d3-scale maps the metre to millimetres linearly and d3-format renders the numbers with three significant digits and the SI prefix.

  @id-paper-millimetres
  @level-quick
  @mode-differential
  Scenario: A person of 1.80 m on paper
    Given the drawing scales 1:500, 1:200, 1:100, 1:50, 1:20 and 1:1
    When the height 1.80 m is converted to paper millimetres
    Then the results are 3.6, 9, 18, 36, 90 and 1800 millimetres, as the fixture states and as d3-scale maps them

  @id-quantity-prefixes
  @level-quick
  @mode-differential
  Scenario: Quantities take the prefix that keeps the number below 1000
    Given the forces, pressures, moments, temperatures, flux densities and powers of the fixture
    When each is written in English and in German
    Then it carries a sensible prefix, three significant digits and the decimal separator of the language, as the fixture states

  @id-significant-digits
  @level-quick
  @mode-differential
  Scenario: The digits are those of d3-format for three significant digits
    Given the powers 12.3456 W and 0.045678 W
    When they are written in English
    Then the number equals the number d3-format renders with the specifier .3r

  @id-text-sizes-constant
  @level-quick
  @mode-differential
  Scenario: Text sizes are constant in paper space
    Given the text kinds annotation and label
    When their sizes are read
    Then they are 2.5 mm and 1.8 mm whatever the scale
