@capability-staffage-sway-keyer
@oracle-numpy-staffage-sway-keyer
@comparison-staffage-structure-v1
Feature: Centre-of-mass sway keyer
  The keyer sways the pelvis sideways so that the centre of mass stands over the foot that carries the body. The stance target comes from the declared contact spans, never from the solved load sharing: with one foot on the ground it is the lateral place of that foot, in double support the two feet are blended by a smoother step across the overlap of their contact intervals. A foot is drawn in to the step half width, the centre of mass travels a share (reach) of the way, and the hip abduction that carries a straight leg sideways is the arc sine of the shift over the leg length. The stance target is the zero-moment point; the centre of mass that realises it is its cart-table inverse, so a body that sways with acceleration does not push the resultant off the foot.

  THE REFERENCE is numpy: it rebuilds the contact intervals from a fine on/off grid of the spans (with the wrap of a looping clip), the weights with a polynomial smoother step, the centre of mass with a real FFT and the abduction with arcsin.

  @id-stance-weights
  @level-quick
  @mode-differential
  Scenario: The weight of each foot follows the declared spans
    Given the spans of a walking clip and a list of instants
    When the weight of each foot is read at every instant
    Then the only foot on the ground weighs 1 and the two feet of a double support blend smoothly from the leaving foot to the landing foot

  @id-stance-target
  @level-quick
  @mode-differential
  Scenario: The stance target is the weighted lateral place of the feet
    Given feet 0.089 m beside the line of the body, drawn in to 0.06 m, and a reach of 0.7
    When the stance target of the centre of mass is read at every instant
    Then it is the reach times the weighted mean of the drawn-in places of the feet

  @id-hip-abduction
  @level-quick
  @mode-differential
  Scenario: The hip abduction carries a straight leg sideways by the arc sine
    Given a leg of 0.9 m and shifts of 0.01, 0.029 and -0.05 m
    When the hip abduction is read
    Then it is the arc sine of the shift over the length of the leg in degrees

  @id-pendulum-centre
  @level-quick
  @mode-differential
  Scenario: The centre of mass is the inverse of the cart-table model
    Given the stance target of the walking clip as the zero-moment point and a centre of mass 0.92 m high
    When the centre of mass that realises it is read at 16 instants of the cycle
    Then every harmonic of the target is divided by one plus height over gravity times the squared angular frequency

  @id-along-target
  @level-quick
  @mode-differential
  Scenario: The fore-aft stance target is the mean place of the loaded anchors
    Given the heel and ball anchors of two feet at known places along the walking direction and a ramp of 0.1 s
    When the fore-aft stance target is read at every instant
    Then every anchor weighs the smoothed on or off of its spans times the weight of its foot, and the target is the weighted mean of the places of the anchors, so the resultant stands over the heel at strike and over the ball at toe-off
