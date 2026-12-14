@capability-staffage-two-node-gagge
@oracle-pythermalcomfort-staffage-gagge
@comparison-ordered-json-v1
Feature: Two-node thermoregulation against pythermalcomfort
  The Gagge two-node model regulates skin blood flow, sweating and wettedness from core and skin temperature; started from the neutral state it is run for sixty minutes like the library.

  THE REFERENCE is pythermalcomfort `two_nodes_gagge` (Gagge, Stolwijk & Nishi 1971), 60 minutes from the neutral state, `round_output=False`. The subject runs the owned body simulation of every fixture case against the stored library values within the tolerances of the fixture; the oracle recomputes the library values live and confirms that the stored values are the library values.

  @id-library-agreement
  @level-quick
  @mode-differential
  Scenario: Core and mean skin temperature, wettedness, blood flow, heat flows and respiration after one hour
    Given a clothed body of 70 kg and 1.8258 m2 in each of the seven fixture conditions from 10 to 35 degrees Celsius, 50 to 80 percent humidity, 0.1 to 1 m/s, 1 to 2 met and 0.4 to 1.5 clo
    When the body is simulated for 3600 seconds from the neutral state
    Then the core temperature, mean skin temperature, wettedness, skin blood flow, sensible and evaporative skin loss and respiratory latent loss agree with the library within the tolerances of the fixture

  @id-response-ordering
  @level-quick
  @mode-differential
  Scenario: The thermoregulatory responses are ordered like the library across the conditions
    Given the seven simulated conditions
    When hot, warm, neutral, cool, cold-windy and walking are compared
    Then wettedness rises with heat, skin temperature falls in the cold wind, skin blood flow falls in the cool, the core rises when walking and walking produces two times 58.2 W/m2

  @id-transient-approach
  @level-quick
  @mode-differential
  Scenario: The transient starts at the neutral set points and approaches the steady state monotonically
    Given the warm condition simulated for 0, 10, 30, 60, 240 and 720 minutes and in the steady state
    When the core temperature is followed over time
    Then it starts at the neutral set points, never falls, never exceeds the steady state and ends within 0.02 K of it

  @id-steady-balance
  @level-quick
  @mode-differential
  Scenario: The steady body balances metabolic heat against respiration, skin loss and zero storage
    Given every condition in the steady state
    When metabolic heat, respiratory heat and skin loss are summed
    Then the storage is zero and the balance closes

  @id-skin-beneath-clothing
  @level-quick
  @mode-differential
  Scenario: The skin beneath the clothing is distinct from the clothing surface
    Given the cool condition with one clo
    When the skin and the clothing surface temperature are read
    Then the skin is more than 5 K warmer than the clothing surface and the clothing surface is warmer than the air
