@capability-staffage-parcel-jet
@oracle-scipy-staffage-parcel-jet
@comparison-ordered-json-v1
Feature: Parcel jet model
  A parcel is a slice of a turbulent jet or plume that entrains ambient air; its motion follows the round-jet law and its ODE.

  THE REFERENCE is scipy: `solve_ivp` (RK45, rtol 1e-10) re-integrates the documented parcel ODE with an independent psychrometric implementation (`brentq`), computed live by python. The owned side asserts its tolerances against the stored re-integration and the closed form, the oracle states the same verdicts from its own integration.

  @id-closed-form-law
  @level-quick
  @mode-differential
  Scenario: Momentum jet follows the closed-form law
    Given an isothermal exhaust jet of 25.5 m/s from a 50 mm nozzle in calm air
    When a parcel is followed for 0.4 s
    Then its distance, speed and radius follow u = U0 / (1 + 2 alpha x / r0) within 1 percent

  @id-momentum-jet
  @level-quick
  @mode-differential
  Scenario: The momentum jet matches the scipy re-integration
    Given the parcel case momentum-jet
    When the parcel is read at several ages
    Then position, radius, speed, temperature excess and condensate match scipy solve_ivp

  @id-hot-jet
  @level-quick
  @mode-differential
  Scenario: The hot jet matches the scipy re-integration
    Given the parcel case hot-jet
    When the parcel is read at several ages
    Then position, radius, speed, temperature excess and condensate match scipy solve_ivp

  @id-condensing-puff
  @level-quick
  @mode-differential
  Scenario: The condensing puff matches the scipy re-integration
    Given the parcel case condensing-puff
    When the parcel is read at several ages
    Then position, radius, speed, temperature excess and condensate match scipy solve_ivp

  @id-condensate-dilution
  @level-quick
  @mode-differential
  Scenario: The exhaled-like puff condenses and the condensate vanishes by dilution
    Given the condensing puff at 0.3 s and at its last age
    When the condensate is read
    Then it exceeds 1e-4 kg/kg early and is smaller late
