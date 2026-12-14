@capability-staffage-radiation-exchange
@oracle-scipy-staffage-radiation-exchange
@comparison-ordered-json-v1
Feature: Grey-body radiation exchange
  Emitted flux is epsilon * sigma * T^4; the net longwave exchange is the sum over sky, ground and surroundings of epsilon * sigma * F * (Ts^4 - T^4), positive when the surface loses heat.

  THE REFERENCE is the CODATA Stefan-Boltzmann constant of scipy with numpy arithmetic, which applies the view factors, the sky at -10 degrees Celsius, the ground at 30 and the surroundings at 20 with its own code. Values are compared at four decimals in W/m2; the subject also asserts the tolerance of the fixture (0.2 percent) against the stored oracle values.

  @id-region-exchange
  @level-quick
  @mode-differential
  Scenario: Emitted flux, net flux, power and coefficient of every region
    Given a warm plate facing up at 33 degrees, a cold wall at 5 degrees, an underside at 25 degrees and a sphere at 20 degrees
    When the thermal field is solved
    Then the emitted flux, the net radiative flux, the power and the secant coefficient equal the oracle of every region

  @id-split-exchange
  @level-quick
  @mode-differential
  Scenario: The net exchange splits into sky, ground and surroundings
    Given the regions of the fixture
    When the net exchange is split by view factor
    Then each part equals the oracle and the parts sum to the net flux

  @id-published-value
  @level-quick
  @mode-differential
  Scenario: Emissivity 0.95 at 33 degrees against 20 degrees gives 75.4 W/m2
    Given a surface of emissivity 0.95 at 33 degrees Celsius facing surroundings of 20 degrees
    When the flux is computed
    Then it is 75.4025 W/m2 within 0.05 percent and equals the oracle

  @id-equal-temperatures
  @level-quick
  @mode-differential
  Scenario: Equal temperatures exchange nothing and the tangent is 4 epsilon sigma T3
    Given a surface and surroundings both at 20 degrees Celsius
    When the flux, the coefficient and the emitted flux of a black body at 0 degrees are computed
    Then the flux is zero, the coefficient is the tangent and the emission is sigma T^4

  @id-signs-and-independence
  @level-quick
  @mode-differential
  Scenario: Loss is positive, gain negative and the emission ignores the environment
    Given the warm plate and the cold wall, and a colder sky of -40 degrees with surroundings of -10 degrees
    When the thermal field is solved for both environments
    Then the warm plate loses and the cold wall gains, the emitted flux is unchanged and the colder environment raises the net loss

  @id-effective-radiant-temperature
  @level-quick
  @mode-differential
  Scenario: The view-factor weighted environment equals one effective radiant temperature
    Given the cold wall of emissivity 0.95 at 5 degrees
    When the flux against the effective radiant temperature is computed
    Then it equals the net radiative flux of the region

  @id-region-totals
  @level-quick
  @mode-differential
  Scenario: Region powers sum into the totals
    Given the four regions
    When the net powers are summed
    Then the total net radiative power equals the sum
