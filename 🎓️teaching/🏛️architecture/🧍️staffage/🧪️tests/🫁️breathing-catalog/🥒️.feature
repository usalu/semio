@capability-staffage-breathing-catalog
@oracle-numpy-staffage-breathing-catalog
@comparison-ordered-json-v1
Feature: The thermal catalog breathes and transpires by rule
  Adults at rest breathe 12 to 16 times a minute with a longer exhalation, the breath emitters sit on head landmarks of the rig, trees transpire (vapour, latent heat) instead of a hot plume and every equipment emitter names a declared operating key.

  THE REFERENCE is numpy: a Python reader of the catalog files that shares no code with the TypeScript fixture loader judges the same rules with numpy comparisons (`isclose`, `all`) and answers the same projection as the owned subject.

  @id-human-census
  @level-quick
  @mode-differential
  Scenario: The catalog has human assets to check
    Given every asset of the catalog read without its volumes
    When the assets with a human body and the adults of at least 40 kg are counted
    Then there are at least 25 humans and at least 24 adults, listed by id

  @id-resting-rate
  @level-quick
  @mode-differential
  Scenario: Every resting pose of an adult breathes 12 to 16 times a minute
    Given the adults and the poses with an activity of at most 1.2 met
    When the pattern of the pose, or the first pattern, is looked up
    Then its rate is between 12 and 16 breaths a minute

  @id-pattern-cycle
  @level-quick
  @mode-differential
  Scenario: Patterns exhale longer than they inhale and sum to one cycle
    Given the breathing patterns of every human asset
    When the exhale fraction is compared with the inhale fraction and the four fractions are summed
    Then the exhale is not shorter than the inhale and the sum is one to nine digits

  @id-breath-emitters
  @level-quick
  @mode-differential
  Scenario: Nose and mouth emitters are breath emitters on head anchors of the rig
    Given the respiration of every human asset and of every passenger
    When the nose and mouth emitters are followed to their anchors and bones
    Then each is a breath emitter on an anchor whose bone is in the rig, and the bone of the body itself is a head bone

  @id-tree-transpiration
  @level-quick
  @mode-differential
  Scenario: Leaves release vapour by transpiration emitters and never as a hot plume
    Given the assets with a leaf region
    When their transpiration and plume emitters are read
    Then transpiration emitters exist and sit on leaf regions and no plume sits on a leaf region

  @id-operating-keys
  @level-quick
  @mode-differential
  Scenario: Equipment emitters name a declared operating key and a real region
    Given every emitter of every asset of the catalog
    When its operating key and region are looked up among the declared ones
    Then every named key and region is declared and every exhaust, flue or fan emitter names a key
