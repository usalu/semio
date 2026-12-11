@capability-staffage-animation
@oracle-mathjs-staffage-foot-plant
@comparison-ordered-json-v1
Feature: Planted feet do not slide
  With root motion `plant`, the root x is integrated at 240 Hz from t = 0. While a contact span is active its anchor keeps the world x it had when the
  span began; when several spans are active the earliest planted one drives the root. A later span that outlasts the driver takes over through a smoothstep
  crossfade over the overlap, so the root position and velocity are continuous at handovers. A looping clip advances the root by `advanceM` per cycle so
  cycles concatenate seamlessly. With ground `auto` the lowest active contact anchor sits on y = 0.

  THE REFERENCE is mathjs: the oracle takes the sampled anchor and root positions of the reference walker and decides the drift, the second differences, the mean speed, the seam and the ground distance with mathjs `abs`, `max`, `min`, `diff` and `mean`, so the verdicts do not share the loops of the subject.

  @id-planted-anchors-hold
  @level-quick
  @mode-differential
  Scenario: A two-leg walker over three cycles holds planted anchors
    Given the reference walker with 0.1 s double-support overlaps
    When the clip is sampled every 1/240 s for three cycles
    Then every planted anchor drifts less than 0.1 mm in x outside the overlaps

  @id-root-continuous
  @level-quick
  @mode-differential
  Scenario: The root x never jumps at handovers or at the loop seam
    Given the reference walker sampled every 1/240 s around three cycles
    When the second difference of the root x and the seam of the loop are measured
    Then the acceleration stays bounded, the mean speed is the advance per cycle over its duration and the seam is the advance

  @id-lowest-on-ground
  @level-quick
  @mode-differential
  Scenario: The lowest active contact anchor stays on y = 0
    Given the reference walker sampled during three cycles
    When the lowest active contact anchor is looked up
    Then it is within the ground tolerance of y = 0
