Feature: Hydronic cooling circuits
  Scenario: Chilled water warms between supply and return
    Given a cooling coil with 7 degrees supply and 12 degrees return
    When the asset is validated and its mid-flow water temperature is sampled
    Then validation accepts the ordered cooling levels and the water is 9.5 degrees
  Scenario: Circuit levels remain ordered
    Given heating or cooling circuit rows with repeated or descending levels
    When the asset is validated
    Then the circuit rows are rejected
