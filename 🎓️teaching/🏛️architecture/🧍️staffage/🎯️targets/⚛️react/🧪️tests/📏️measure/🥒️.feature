Feature: Human-readable measurements
  Scenario: Values use a suitable unit and three significant digits
    Given a length of 0.012345 metres and a mass of 0.00025 kilograms
    Then they are displayed in English as "1.23 cm" and "250 mg"
    And in German the length is displayed as "1,23 cm"
  Scenario: Rounding near a unit boundary uses the larger unit
    Given a power of 999.9 watts
    Then it is displayed as "1 kW"
