@capability-staffage-respiration
@oracle-coolprop-scipy-staffage-respiration
@comparison-ordered-json-v1
Feature: Respiration
  Breathing is a continuous phase over the absolute timeline with half-sine flow whose integral is the tidal volume.

  THE REFERENCE is scipy `quad` for every integral of the half-sine flow, an independent breath ledger of the clip tracks, CoolProp for the respiratory heat of the exhaled state and the ASHRAE regression that the thermal solver approximates. The subject is the owned respiration module.

  @id-flow-integral
  @level-quick
  @mode-differential
  Scenario: Flow integral equals the tidal volume for the rest, active and mixed pattern
    Given the breathing patterns rest, active and mixed
    When the flow is integrated over one breath
    Then the exhaled and the inhaled volume equal the tidal volume
    And scipy quad of the same half-sine agrees

  @id-interval-volumes
  @level-quick
  @mode-differential
  Scenario: The exhaled volumes of consecutive emission intervals add up to the tidal volumes
    Given the switch clip that breathes rest and then active
    When the exhaled volume of 420 consecutive intervals of one thirtieth of a second is summed
    Then the sum is two resting and two active tidal volumes

  @id-lung-volume
  @level-quick
  @mode-differential
  Scenario: Lung volume is continuous, zero at breath boundaries and its derivative is minus the flow
    Given the resting pattern
    When the lung volume is read at the start, at the end and in the pause of a breath and differentiated over three breaths
    Then it is zero at the boundaries, the tidal volume in the pause and its time derivative equals minus the flow

  @id-pattern-change
  @level-quick
  @mode-differential
  Scenario: Patterns change without a phase jump
    Given a clip whose breathing track switches the pattern at 7 s and 14 s
    When the phase is sampled every millisecond
    Then it never decreases and never advances faster than the rate in effect
    And a new pattern starts at a breath boundary where the lung is at functional residual capacity

  @id-cycle-integral
  @level-quick
  @mode-differential
  Scenario: The cycles equal the integral of the rate in effect
    Given the switch clip
    When the rate over 30 s is integrated
    Then the integral equals the phase within 0.02 cycles

  @id-loop-continuation
  @level-quick
  @mode-differential
  Scenario: The phase continues across clip loops
    Given a looping walk clip of 1.2 s
    When the phase is sampled over 40 s
    Then no loop boundary resets or jumps it

  @id-route-shares
  @level-quick
  @mode-differential
  Scenario: The exhaled volume is routed by pattern
    Given the nose, mouth and nose-and-mouth patterns and an asset without a nose emitter
    When the shares of the nose and the mouth are read
    Then a nose pattern exhales through the nose, a mouth pattern through the mouth, a mixed pattern half and half and a missing emitter is carried by the other

  @id-chest-motion
  @level-quick
  @mode-differential
  Scenario: Chest motion follows lung volume
    Given chest motion of 1.5 degrees at the resting tidal volume
    When the lung holds the resting tidal volume, three times that volume and no volume
    Then the chest has rotated by 1.5, 4.5 and 0 degrees and the abdomen follows in proportion

  @id-no-respiration
  @level-quick
  @mode-differential
  Scenario: An asset without respiration has no respiratory state
    Given a machine without respiration
    When its respiratory state is read
    Then there is none

  @id-respiratory-heat
  @level-quick
  @mode-differential
  Scenario: Respiratory heat matches CoolProp
    Given the exhaled state of 34 degrees and 95 percent humidity into 20 degrees and 50 percent
    When the respiratory heat is computed for every pattern
    Then sensible and latent heat and the dry air flow agree with CoolProp within 2 percent
    And the magnitude of the resting pattern agrees with the ASHRAE regression used by the thermal solver

  @id-passenger-patterns
  @level-quick
  @mode-differential
  Scenario: Each subject has its own pattern, phase and tidal volume
    Given a carrier with a toddler on the hip
    When the primary body, the toddler and an unknown subject are addressed
    Then each answers with its own pattern, rate, phase and tidal volume and the unknown subject answers none

  @id-passenger-volumes
  @level-quick
  @mode-differential
  Scenario: Each subject integrates to its own tidal volume
    Given the carrier at rest
    When the exhaled volume of one breath is integrated for the toddler and for the primary body
    Then it is 0.12 litres and 0.5 litres
