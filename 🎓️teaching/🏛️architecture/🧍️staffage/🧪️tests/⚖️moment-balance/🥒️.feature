@capability-staffage-moment-balance
@oracle-numpy-staffage-moment-balance
@comparison-staffage-structure-v1
Feature: Moment balance and the sideways channel
  A leg of 8 kg stands with a footprint of 0.25 m by 0.1 m, its centre 0.09 m to the left of the line of the body. A torso of 62 kg opens the sideways channel of its joint with `swayMinM` and `swayMaxM`: the offset `dz` moves it along the joint axis of its parent, left is +. The moment residual of the structure solver, taken about the centre of mass, is the normal force times the distance by which the resultant lies outside the patch of the foot. The check rule is the physics of the contact: the centre of pressure may lie anywhere in the convex hull of the loaded patches (roll and pitch only that way), a free moment about the normal is carried up to the torsional friction mu·N·r, and the tangential force stays in the friction cone; an instant fails when the contacts cannot give the wrench by more than the weight times 1 mm, and the rule names its cause.

  THE REFERENCE is numpy and scipy: the centre of mass and the residual moment are summed with numpy cross products from the masses and the stated places, independently of the solver; the feasibility is judged by scipy `linprog` (HiGHS) on its own corner-load programme and by its closed form (clamped centre of pressure, mu·N·r with the mean radius from scipy `dblquad`).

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
  Scenario: The contacts must be able to give the wrench; the rule names the cause
    Given the torso at rest, over the foot and past the foot, a heel and a ball patch with the centre of mass in the gap between them, and a couple of 20 and of 60 N·m about the vertical on a foot of friction 0.6
    When it is judged whether the contacts can give the wrench that holds the body, with a tolerance of the weight times 1 mm
    Then the torso at rest and past the foot fail as lateral by the weight times the overhang, the gap case passes inside the hull of the two patches, the couple of 20 N·m passes within the torsional friction mu·N·r and the couple of 60 N·m fails as yaw by the excess

  @id-mean-radius
  @level-quick
  @mode-differential
  Scenario: The lever of the torsional friction is the mean distance of the patch from its centre
    Given patches of 0.25 by 0.1, 0.07 by 0.065 and 0.1 by 0.1 m
    When the mean distance of their points from the centre is computed
    Then it equals the double integral of the distance over the patch divided by its area

  @id-limits
  @level-quick
  @mode-differential
  Scenario: Sideways travel respects the limits of its joint
    Given a sideways channel limited to 0.05 m either way
    When an offset of 0.2 m, -0.2 m and 0.03 m is realised
    Then the realised travel is 0.05 m, -0.05 m and 0.03 m
