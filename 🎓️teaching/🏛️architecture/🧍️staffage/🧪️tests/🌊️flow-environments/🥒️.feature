@capability-staffage-flow-environments
@oracle-coolprop-staffage-flow-environments
@comparison-ordered-json-v1
Feature: The flow view answers the environment
  Temperature and humidity of the ambient air decide which way air moves, how much vapour it carries and whether fog forms.

  THE REFERENCE is CoolProp humid air (dew point, saturation humidity ratio, enthalpy), cross-checked with psychrolib, computed live by python for every reference environment preset of the catalog: the mixing line of exhaled air (34 degrees, 95 percent) and ambient air decides whether breath fogs, and Newton's law of cooling gives the direction of a body plume.

  @id-preset-coverage
  @level-quick
  @mode-differential
  Scenario: The expectations cover every preset of the catalog
    Given the reference environment presets of the catalog
    When the expectations of the fixture are read
    Then there is one row per preset in catalog order, fog is decisive both ways and the plume goes both up and down

  @id-dew-point-and-fog
  @level-quick
  @mode-differential
  Scenario: Dew point and fog in a reference environment
    Given a breathing person in each reference environment preset
    When the flow field is developed
    Then the dew point of its legend matches CoolProp and psychrolib within 0.2 K (below 0 degrees within 0.5 K under their frost point, the model has no ice phase)
    And fog is shown exactly when CoolProp's mixing line of exhaled and ambient air is supersaturated

  @id-plume-direction
  @level-quick
  @mode-differential
  Scenario: A body's plume follows the temperature difference
    Given a body of 28 degrees surface temperature in each reference environment preset
    When the flow field is developed
    Then its plume rises where the air is colder than the body and sinks where it is warmer, with its puffs above or below the source by the travel of the fixture

  @id-no-difference-no-flow
  @level-quick
  @mode-differential
  Scenario: No temperature difference, no flow
    Given a body as warm as the air, and a machine that is switched off
    When the flow field is developed
    Then there are no streams and no puffs
