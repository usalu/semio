@capability-staffage-volume-traps
@oracle-shapely-staffage-volume-traps
@comparison-ordered-json-v1
Feature: The volume validator names the traps of a single solid
  `volumeTrapIssues` reports `volume-revolve-implied-closure` for an open revolve profile that is closed through the axis, `volume-taper-uniform` and `volume-taper-degenerate` for a `taperTo` read as [scale u, scale v], and `volume-loft-fold` for consecutive loft sections that overlap, each with a path under `volumes.50.body[...]` and an English and a German message. THE REFERENCE is shapely: it decides the revolve closure by the validity and area of the closing polygon, the loft fold by the intersection of consecutive section segments of the planar path, and the taper by the documented factor rule.

  @id-sample-clean
  @level-quick
  @mode-differential
  Scenario: The sample figure carries no trap
    Given the sample figure
    When every solid of its volumes is judged
    Then no code is reported

  @id-revolve-closure
  @level-quick
  @mode-differential
  Scenario: An open revolve profile is closed through the axis
    Given the revolve vectors added to the 1:50 body of the sample figure
    When the profile is judged
    Then a profile that stays off the axis at both ends and closes into a valid polygon of non-zero area is reported, and a loop, a profile reaching the axis and a two-point profile are not

  @id-taper-factors
  @level-quick
  @mode-differential
  Scenario: A taper read as scale u and v
    Given the extrude vectors with taperTo [1, 0], [1, 0.5], [0.4, 0.4] and [0, 0]
    When the factors are judged
    Then equal factors that are not 1 are uniform, both zero are degenerate and the others are fine

  @id-loft-fold
  @level-quick
  @mode-differential
  Scenario: Overlapping loft sections fold
    Given a straight loft and a loft whose path turns back
    When consecutive sections are judged
    Then only the hairpin folds

  @id-issue-shape
  @level-quick
  @mode-differential
  Scenario: Every finding has a path and two messages
    Given the findings of all vectors
    When their path and messages are read
    Then the path starts with volumes.50.body and both messages are longer than twenty characters
