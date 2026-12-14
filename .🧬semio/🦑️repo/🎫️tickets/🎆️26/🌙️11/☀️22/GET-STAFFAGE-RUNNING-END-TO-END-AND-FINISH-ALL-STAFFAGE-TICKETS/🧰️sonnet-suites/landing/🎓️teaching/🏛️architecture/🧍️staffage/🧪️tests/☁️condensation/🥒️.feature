@capability-staffage-condensation
@oracle-coolprop-staffage-condensation
@comparison-ordered-json-v1
Feature: Condensation
  Exhaled air mixing with colder ambient air becomes supersaturated along the mixing line and condenses.

  THE REFERENCE is CoolProp (`HAPropsSI` humid air on IAPWS-95 water, `PropsSI` saturated liquid enthalpy) with scipy `brentq` on the saturation adjustment, computed live by python. The subject is the owned air-transport module; it judges against the CoolProp values stored in the fixture with the tolerances of the fixture, the oracle reproduces those stored values live and states the same verdicts.

  @id-saturation-humidity-ratio
  @level-quick
  @mode-differential
  Scenario: The saturation humidity ratio matches CoolProp
    Given the saturation states of the fixture at 0.5, 5, 10, 20, 34 and 40 degrees
    When the saturation humidity ratio is computed at the fixture pressure
    Then it is within 0.2 percent of CoolProp

  @id-saturation-enthalpy
  @level-quick
  @mode-differential
  Scenario: The enthalpy of saturated air matches CoolProp up to the reference-state constant
    Given the saturation states of the fixture
    When the enthalpy is computed and shifted by the offset of the first state
    Then it is within 0.4 percent plus 150 J/kg of CoolProp

  @id-mixing-line
  @level-quick
  @mode-differential
  Scenario: The mixing line finds the temperature and condensate of CoolProp
    Given exhaled air at 34 degrees and 95 percent humidity mixed with ambient air at 0, 5, 10 and 20 degrees by a dry-air mass fraction
    When the mixture is brought to saturation equilibrium
    Then its temperature and liquid water match CoolProp within 0.15 K and 0.03 g/kg, the saturation flag agrees and more than ten mixtures condense

  @id-conservation
  @level-quick
  @mode-differential
  Scenario: The adjustment conserves total water and enthalpy
    Given every mixing row of the fixture
    When the saturation adjustment is applied
    Then vapour plus liquid equals the total water and the enthalpy with liquid equals the mixing enthalpy

  @id-cold-and-warm
  @level-quick
  @mode-differential
  Scenario: Cold ambient mixtures condense and warm humid dilutions do not
    Given the mixture of 30 percent exhaled air with ambient air at 0 degrees and of 5 percent with ambient air at 20 degrees
    When the liquid water of each is computed
    Then the cold mixture holds liquid water and the warm one none
