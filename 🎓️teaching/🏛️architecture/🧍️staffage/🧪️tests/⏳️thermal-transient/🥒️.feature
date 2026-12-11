@capability-staffage-thermal-transient
@oracle-scipy-coolprop-staffage-thermal-transient
@comparison-ordered-json-v1
Feature: Transient thermal response
  A lumped region relaxes towards its steady state with the time constant C/G, as the exact exponential for constant forcing: monotone, without overshoot, a pure function of the absolute time, slow for the body core and fast for the skin, periodic for a looping clip and independent of the drawing scale.

  THE REFERENCE is scipy `solve_ivp` (LSODA, rtol 1e-10) of the nonlinear lumped energy balance with CoolProp air properties, computed live by python; for the body scenarios a two-node (skin, core) model integrated with scipy. The owned side judges against the fixture values written by the same library and states the verdicts of the old tolerances; the oracle recomputes the library and states the same verdicts.

  @id-step-response
  @level-quick
  @mode-differential
  Scenario: The step response follows the nonlinear oracle
    Given a sunlit passive plate and a plate heated from inside at the times of the fixture
    When the surface temperatures are solved
    Then every response is within 0.25 K of the scipy solution and the initial and final steady states are within 0.05 K

  @id-monotone-approach
  @level-quick
  @mode-differential
  Scenario: The steady state is approached monotonically
    Given both plates between 5 s and 4000 s in steps of 47 s
    When the surface temperature is read
    Then it never falls and never exceeds the steady temperature

  @id-time-constant
  @level-quick
  @mode-differential
  Scenario: The time constant C/G gives 63 percent of the step
    Given both plates and their time constant
    When the response after one time constant is read
    Then it lies between 55 and 72 percent of the step and the time constant exceeds 100 s

  @id-exact-exponential
  @level-quick
  @mode-differential
  Scenario: Constant forcing relaxes as the exact exponential
    Given relaxations of 0 to 10 over one time constant, over a huge step and with a zero time constant
    When they are computed
    Then they equal 10 (1 - exp(-1)) to 12 digits, 10 and 10

  @id-history-plan
  @level-quick
  @mode-differential
  Scenario: The history is planned on an absolute grid
    Given the plan for 5000 s and 5001 s with the time constant 600 s
    When the plans are compared
    Then the grid is shared, the plan is a pure function of the time, it ends at the time and has at most 181 times

  @id-scrub-equals-play
  @level-quick
  @mode-differential
  Scenario: Scrubbing in any order gives the temperatures of playing forward
    Given the heated plate at 200, 700, 1500 and 3000 s forward and shuffled
    When the surface temperatures are solved
    Then they are identical

  @id-body-cooling
  @level-quick
  @mode-differential
  Scenario: The skin cools within minutes and the core over hours
    Given a walking commuter stepping from the office into the winter cold
    When skin and core are solved after 0, 300, 900 and 3600 s
    Then the skin never warms and falls by more than 0.5 K within 900 s, and the core moves less than 0.2 K in 300 s and less than 1.5 K in an hour

  @id-clip-periodic
  @level-quick
  @mode-differential
  Scenario: A looping clip has a periodic response
    Given a looping clip at three and four periods
    When coat and core temperatures are solved
    Then they differ by less than 0.05 K

  @id-clip-purity
  @level-quick
  @mode-differential
  Scenario: Repeated and interleaved clip queries agree exactly
    Given the same clip time queried, with another time in between
    When the coat temperature is solved
    Then both results are identical

  @id-scale-independence
  @level-quick
  @mode-differential
  Scenario: The drawing scale does not matter
    Given the standing commuter at the scales 1:200, 1:100 and 1:50
    When the thermal state is solved
    Then it equals the state without scale
