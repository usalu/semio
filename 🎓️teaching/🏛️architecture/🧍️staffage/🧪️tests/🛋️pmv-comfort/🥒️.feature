@capability-staffage-pmv-comfort
@oracle-pythermalcomfort-staffage-pmv-comfort
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Thermal comfort by ISO 7730 against pythermalcomfort
  The predicted mean vote and the predicted percentage dissatisfied follow from air temperature, mean radiant temperature, relative air speed, humidity, activity in met and clothing in clo.

  THE REFERENCE is pythermalcomfort `pmv_ppd_iso` (model 7730-2005, inputs unlimited so the extrapolation is compared too). The subject hands over the votes its comfort model computed; the oracle computes them again and judges them within 0.01 for the vote and 0.1 percent for the dissatisfied.

  @id-pmv-ppd-cases
  @level-quick
  @mode-differential
  Scenario: PMV and PPD of a clothed person
    Given every case of the fixture with air and mean radiant temperature, relative air speed, humidity, activity in met and clothing in clo
    When the ISO 7730 comfort is evaluated
    Then the predicted mean vote and the predicted percentage dissatisfied equal pythermalcomfort within 0.01 and 0.1 and the sensation class is the same

  @id-unit-conversions
  @level-quick
  @mode-differential
  Scenario: Clo and met convert with the ISO constants
    Given the constants of ISO 9920 and ISO 8996
    When clo and met are converted
    Then one clo is 0.155 m2K/W, one met is 58.15 W/m2, the clo conversion round-trips and 1.2 met are 69.78 W/m2

  @id-relative-air-speed
  @level-quick
  @mode-differential
  Scenario: The relative air speed adds the activity only above 58 W/m2
    Given an air speed of 0.1 m/s at 0.9, 1 and 2 met
    When the relative air speed is evaluated
    Then it adds 0.0052 times the metabolic rate above 58 W/m2

  @id-validity-limits
  @level-quick
  @mode-differential
  Scenario: Inputs outside the ISO limits are flagged
    Given the neutral office and air of 5 degrees Celsius, mean radiant temperature 5 degrees Celsius, relative air speed 1 m/s, 70 percent humidity, 1.4 met and 1.5 clo
    When the ISO 7730 comfort is evaluated
    Then the neutral office is valid and the cold case is marked as outside the validity limits of air, radiant temperature and vote

  @id-monotone-response
  @level-quick
  @mode-differential
  Scenario: Warmer air, more activity and more clothing raise the vote, wind lowers it
    Given a reference person at 22 degrees Celsius
    When air temperature, radiant temperature, activity, clothing or wind change one at a time
    Then the vote rises with warmth, activity and clothing and falls with wind

  @id-ppd-floor-and-classes
  @level-quick
  @mode-differential
  Scenario: PPD never falls below 5 percent and the sensation classes are ordered
    Given every case of the fixture and the votes from -3 to 3
    When the dissatisfied and the sensation classes are evaluated
    Then every PPD is at least 5 percent and the classes run cold, cool, slightly-cool, neutral, slightly-warm, warm, hot

  @id-clothing-readback
  @level-quick
  @mode-differential
  Scenario: The clo of the Gagge asset is read back from its clothing layer and feeds the same comfort
    Given the cases of the two-node Gagge fixture with their clothing layer and environment
    When the clothing insulation and the body comfort of the asset are evaluated
    Then the clo equals the clo of the case and the vote equals pythermalcomfort within 0.01

  @id-asset-without-body
  @level-quick
  @mode-differential
  Scenario: An asset without a body has no clothing insulation
    Given an asset whose thermal model has no body
    When the clothing insulation is evaluated
    Then there is none
