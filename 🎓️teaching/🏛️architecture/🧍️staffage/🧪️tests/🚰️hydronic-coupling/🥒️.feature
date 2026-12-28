@capability-staffage-hydronic-coupling
@oracle-scipy-coolprop-staffage-hydronic
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Water-bearing thermal regions
  A language-agnostic specification; the cases live in `🧫️fixtures/🚰️hydronic-coupling/🔣️.json`. THE REFERENCE is scipy `solve_ivp` (LSODA) of the nonlinear lumped balances with CoolProp air properties: the subject hands over the temperatures the owned thermal solver computed and the oracle integrates the balances again and judges them within the tolerances of the fixture.

  @id-plate-circuit-water
  @level-quick
  @mode-differential
  Scenario: A plate takes the circuit water of its place along the flow
    Given a plate that conducts from circuit water at a place along the flow, interpolated from the supply and return rows at the operating level
    When the circuit water temperature is evaluated for every plate case
    Then it equals the oracle within 1e-9 K

  @id-plate-response
  @level-quick
  @mode-differential
  Scenario: A plate heated or cooled by the water of a circuit follows the oracle response
    Given every plate case of the fixture
    When its transient thermal response is solved at the times of the fixture
    Then the surface temperature equals the oracle within 0.05 K

  @id-plate-steady
  @level-quick
  @mode-differential
  Scenario: A plate settles short of its water and the supply
    Given every plate case of the fixture
    When its steady temperature is solved
    Then it equals the oracle steady state within 0.05 K, no surface temperature passes beyond the water temperature or the supply temperature, and a heating circuit gives heat while a chilled circuit takes it

  @id-coupled-rows
  @level-quick
  @mode-differential
  Scenario: A coupled wall follows the oracle water and wall temperatures including the boiling cap
    Given a wall whose wetted share conducts from the water of another region and a water region heated by a constant power with a boiling cap
    When the transient thermal response is solved at the times of the fixture
    Then the water and wall temperatures equal the oracle within 0.6 K and 0.6 K

  @id-coupled-plateau
  @level-quick
  @mode-differential
  Scenario: The wall stays within a few kelvin of the water on the plateau
    Given the coupled wall at 300 s
    When the plateau is solved
    Then the water is at the boiling point, the wall is within 6 K of it and its steady temperature equals the oracle within 0.05 K

  @id-coupled-conversion
  @level-quick
  @mode-differential
  Scenario: The plateau conversion is the heating less the losses and the heat taken by the wall
    Given the coupled wall at 300 s
    When the conversion power is read
    Then it equals the oracle within 3 percent

  @id-wall-below-water
  @level-quick
  @mode-differential
  Scenario: The wall never exceeds the water
    Given the coupled wall every 25 s from 5 s to 300 s
    When water and wall are solved
    Then the wall is never warmer than the water

  @id-radiator-below-supply
  @level-quick
  @mode-differential
  Scenario: Every radiator surface stays at or below the supply temperature
    Given the catalog panel radiator in the rated, comfort, night and off poses
    When the poses are solved
    Then every hydronic surface and steady temperature is at or below the supply temperature of 75 degrees

  @id-radiator-output
  @level-quick
  @mode-differential
  Scenario: The front plate falls from supply to return and delivers about the EN 442 output
    Given the catalog panel radiator at the rated pose
    When it is solved
    Then the upper front band is warmer than the middle band and the middle band warmer than the lower band, the upper band is below 75 degrees and the total conducted output is between 1.05 and 1.3 kW

  @id-vessels
  @level-quick
  @mode-differential
  Scenario: The wall of the kettle and the pot follows the water within a few kelvin at the plateau
    Given the catalog electric kettle at 195 s and cooking pot at 340 s
    When the clips are solved on the plateau
    Then the water is at 100 degrees and the wall stays within 6 K below it
