@capability-staffage-asset-power
@oracle-d3-array-mathjs-staffage-asset-power
@comparison-ordered-json-v1
Feature: Total power of an asset

  The power of an asset is the sum over all its elements, derived from its authored thermal model: the metabolic heat of every living body in the default pose plus the rated power of every machine, device, lamp, stove or heating circuit. An asset without such an element has 0 W.

  THE REFERENCE is d3-array (`fsum`, `sort`, `descending`, `every`) for the sums and orders and mathjs for the metabolic heat `max(basal, met * metW * area)`; the hand-derived vectors of the fixture state the parts of the cooking person, the diesel generator and the oak tree. The owned side states the same verdicts from the owned `powerOf` with plain arithmetic.

  @id-hand-derived-vectors
  @level-quick
  @mode-differential
  Scenario: A person cooking, a machine and a tree match the hand-derived vector
    Given the person cooking at the hob, the diesel generator whose default pose is switched off and an oak tree
    When the total power and its elements are derived
    Then the total is the hand-derived total within the tolerance and the elements, rounded to two decimals, are the hand-derived parts

  @id-exact-sum
  @level-quick
  @mode-differential
  Scenario: The total is the exact sum of its elements
    Given the cases of the fixture
    When the elements are summed exactly
    Then the total equals the sum within 1e-9 and the total power helper returns the same total

  @id-metabolic-heat
  @level-quick
  @mode-differential
  Scenario: The metabolic heat of every body agrees with the formula
    Given at least forty bodies of the catalog
    When their body element is compared with max(basal, met times metabolic rate times skin area)
    Then every body agrees within 1e-9

  @id-passengers
  @level-quick
  @mode-differential
  Scenario: Passengers add their heat to the carrier
    Given the carriers of the catalog
    When the passenger elements are counted
    Then there is one per declared passenger and there are at least two carriers

  @id-finite-non-negative
  @level-quick
  @mode-differential
  Scenario: Power is never negative or non-finite
    Given every catalog asset
    When its total power is derived
    Then it is finite, not negative and positive exactly when it has a body, a passenger or a rated region

  @id-nameplate
  @level-quick
  @mode-differential
  Scenario: Operating heat and heating circuits carry a nameplate
    Given every catalog asset with operating heat or a heating circuit
    When its regions are read
    Then at least one region states a rated power

  @id-rating-basis
  @level-quick
  @mode-differential
  Scenario: Every rating has a basis and 0 W exactly when passive
    Given every rated region
    When its basis is read
    Then the basis exists and equals passive exactly when the rating is 0 W

  @id-engine-rating
  @level-quick
  @mode-differential
  Scenario: Engines count at their rated output
    Given the wheel loader, the city car and the heat pump outdoor unit
    When their total power is derived
    Then the loader exceeds 100 kW, the car 50 kW and the heat pump stays below 5 kW

  @id-largest-first
  @level-quick
  @mode-differential
  Scenario: Elements are sorted largest first
    Given every catalog asset
    When the powers of its elements are read
    Then they are in descending order

  @id-manifest-in-step
  @level-quick
  @mode-differential
  Scenario: The manifest agrees with the assets
    Given every catalog asset and its manifest entry
    When the manifest power is compared with the derived power
    Then it is within the power tolerance and the validator reports no manifest-power-mismatch

  @id-stale-manifest
  @level-quick
  @mode-differential
  Scenario: A stale manifest power is reported
    Given the manifest with 1900 W for the electric kettle
    When the manifest is validated
    Then exactly one manifest-power-mismatch is reported

  @id-rating-validation
  @level-quick
  @mode-differential
  Scenario: Invalid ratings are refused
    Given the electric kettle with a rating without a basis, a basis without a rating, a negative rating and a passive rating above 0 W
    When the asset is validated
    Then power-rated-invalid is reported at the path of the rating, and valid ratings are accepted
