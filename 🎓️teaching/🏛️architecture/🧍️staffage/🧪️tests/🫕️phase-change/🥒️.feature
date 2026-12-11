@capability-staffage-phase-change
@oracle-coolprop-scipy-staffage-phase-change
@comparison-ordered-json-v1
Feature: Phase change of a heated region
  A heated region holds the phase-change point and the surplus power becomes converted mass. The cases and the stored oracle values live in 🧫️fixtures/🫕️phase-change/🔣️.json.

  THE REFERENCE is scipy `solve_ivp` (LSODA with a terminal event at the phase-change point) of the nonlinear lumped balance with CoolProp air properties, IAPWS-95 saturation pressure and latent heat of boiling, and the energy-balance closure of the plateau. The subject solves the owned transient thermal response of the kettle-water and ice-plate cases and the electric kettle of the catalog; the oracle integrates the same lumped balance and certifies the stored values and the physical statements.

  @id-oracle-trajectory
  @level-quick
  @mode-differential
  Scenario: Plateau and converted mass of kettle-water and ice-plate follow the oracle
    Given a region heated from inside with a constant power and a phase change declared on its material
    When the transient thermal response is solved at the times of the fixture
    Then the temperature equals the oracle temperature within 0.05 K and the converted mass equals the oracle mass within 0.1 g
    And the conversion power equals the surplus of the heating over the losses at the point within 0.2 percent

  @id-plateau-bounds
  @level-quick
  @mode-differential
  Scenario: The temperature never exceeds the point and holds it exactly on the plateau
    Given the two heated regions sampled every 11 seconds up to 900 s
    When the temperature and the conversion are read
    Then the temperature stays at or below the point, holds it from 70 s after the oracle crossing on, conversion starts only there and no conversion happens before

  @id-plateau-balance
  @level-quick
  @mode-differential
  Scenario: Energy balance on the plateau
    Given a region resting on its plateau
    When the conducted heat, radiation, convection, latent heat and conversion are read
    Then the heat conducted into the region equals radiation plus convection plus latent heat including the conversion
    And the converted mass rate times the latent heat equals the conversion power and the power equals the oracle plateau power

  @id-mass-accumulation
  @level-quick
  @mode-differential
  Scenario: The converted mass accumulates as the plateau rate times the elapsed time
    Given the last two times of the fixture on the plateau
    When the converted masses are subtracted
    Then the difference equals the plateau rate times the elapsed time within 2 percent

  @id-energy-closure
  @level-quick
  @mode-differential
  Scenario: The energy supplied equals the stored energy plus the losses plus the latent heat of the converted mass
    Given the oracle rows of both regions
    When the closure of every time is read
    Then it stays within 0.1 percent of the supplied energy

  @id-steady-state
  @level-quick
  @mode-differential
  Scenario: The steady state of constant inputs is the point with no accumulated mass
    Given a region under constant inputs
    When it is solved in the steady state
    Then its temperature is the point, no mass is accumulated and the conversion power equals the oracle plateau power

  @id-uncapped-overshoot
  @level-quick
  @mode-differential
  Scenario: Only the phase change caps the temperature
    Given the same region without a phase change
    When it is solved after 900 s
    Then its temperature exceeds the point by more than 1 K and no mass is converted

  @id-region-override
  @level-quick
  @mode-differential
  Scenario: The region overrides the material
    Given a phase change declared on the region at a point 30 K lower
    When the transient thermal response is solved
    Then the region holds the point of the region and the conversion power equals the mass rate times the latent heat of the region

  @id-water-constants
  @level-quick
  @mode-differential
  Scenario: The declared boiling point and latent heat of water match CoolProp at 1 atm
    Given the water of the electric kettle and the water of the kettle-water fixture
    When their boiling point and latent heat are compared with CoolProp
    Then they agree within 0.05 K and 0.2 percent

  @id-kettle-operating-level
  @level-quick
  @mode-differential
  Scenario: The element is at its rated level for the whole boil clip
    Given the electric kettle boil clip with the element at its rated level throughout
    When the operating level is evaluated between 0.5 s and 200 s
    Then it rises linearly to the rated level within one second and stays there

  @id-kettle-heating
  @level-quick
  @mode-differential
  Scenario: The kettle heats to 100 degrees in about three minutes and holds it
    Given the electric kettle at a constant 2 kW in the neutral office
    When the thermal field is solved
    Then the water is below 80 degrees at 120 s and below 97 degrees at 170 s, holds 100 degrees from 185 s and converts more than 1500 W at 184 s

  @id-kettle-evaporation
  @level-quick
  @mode-differential
  Scenario: The evaporation is about 0.8 g/s on the plateau and a few hundredths of a gram per second before
    Given the electric kettle at a constant 2 kW
    When the evaporation rate is read before and during the boil
    Then it is below 0.05 g/s at 100 s, between 0.75 and 0.85 g/s at 195 s and more than 5 g have been converted

  @id-kettle-steam-vent
  @level-quick
  @mode-differential
  Scenario: The steam vent flow follows the evaporation rate
    Given the electric kettle at a constant 2 kW
    When the transport of the steam emitter is solved before and during the boil
    Then the vent flow rises more than tenfold and its ratio equals the ratio of the evaporation rates within 15 percent
