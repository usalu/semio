@capability-staffage-moment-balance
@oracle-numpy-staffage-moment-balance
@comparison-staffage-structure-v1
Feature: Moment balance and the sideways channel
  A leg of 8 kg stands with a footprint of 0.25 m by 0.1 m, its centre 0.09 m to the left of the line of the body. A torso of 62 kg opens the sideways channel of its joint with `swayMinM` and `swayMaxM`: the offset `dz` moves it along the joint axis of its parent, left is +. The moment residual of the structure, taken about the centre of mass, is the normal force times the distance by which the resultant lies outside the patch of the foot; the check rule fails an instant above the weight times 1 mm and names its cause.

  THE REFERENCE is numpy: the centre of mass, the reaction at the nearest point of the patch and the residual moment are summed with numpy cross products from the masses and the stated places, independently of the solver.

  @id-sway-moves-centre
  @level-quick
  @mode-differential
  Scenario: The sideways channel carries the torso and moves the centre of mass
    Given the torso swayed 0, 0.09 and 0.2 m to the left
    When the centre of mass of the solved structure is read
    Then its lateral place is the mass weighted mean of the leg at 0 and the torso at the sway

  @id-residual-moment
  @level-quick
  @mode-differential
  Scenario: The residual moment is the normal force times the overhang of the resultant
    Given the torso at rest, over the foot and past the foot
    When the moment residual about the centre of mass is solved
    Then it is the weight times the distance outside the patch about the walking direction and zero elsewhere

  @id-rule-verdict
  @level-quick
  @mode-differential
  Scenario: The rule fails above the tolerance and names the cause
    Given a tolerance of the weight times 1 mm
    When the moment balance of each instant is judged
    Then the torso at rest and past the foot fail as lateral with their overhang and the torso over the foot passes

  @id-limits
  @level-quick
  @mode-differential
  Scenario: Sideways travel respects the limits of its joint
    Given a sideways channel limited to 0.05 m either way
    When an offset of 0.2 m, -0.2 m and 0.03 m is realised
    Then the realised travel is 0.05 m, -0.05 m and 0.03 m
