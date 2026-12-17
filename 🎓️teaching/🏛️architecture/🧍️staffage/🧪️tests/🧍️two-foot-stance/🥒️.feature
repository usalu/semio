@capability-staffage-structure-stance
@oracle-anastruct-staffage-structure
@comparison-staffage-structure-v1
Feature: Two-foot stance of a person-like rig
  The feet of an anatomical rig share the load by the lever rule, a hand load flips which foot carries more and the shoulder moment is load times perpendicular lever arm. THE REFERENCE is anastruct, a finite-element library: a beam on hinge and roller gives the foot reactions, direct lever arms give the joint load at the shoulder and the subtree resultant gives the joint load of the trunk.

  @id-lever-rule
  @level-quick
  @mode-differential
  Scenario: Lever rule between the feet
    Given an anatomical rig with masses, two ground contacts 0.30 m apart and the centre of mass right of the midpoint
    When the structure is solved with the arm hanging down, reaching right and reaching left with a 150 N load at the hand
    Then each foot carries the weight share given by the lever rule, each contact pressure is the reaction over the footprint area, and the residual vanishes

  @id-shoulder-load
  @level-quick
  @mode-differential
  Scenario: The shoulder transmits the lever-arm load
    Given the same three scenarios
    When the joint load at the shoulder is read
    Then moment, axial force, shear force and both force components equal the direct lever-arm sums

  @id-heavier-foot
  @level-quick
  @mode-differential
  Scenario: A hand load flips the heavier foot
    Given the arm hanging, reaching right and reaching left
    When the reactions of both feet are compared
    Then the foot on the side of the load carries more

  @id-lift-off
  @level-quick
  @mode-differential
  Scenario: The far foot lifts off
    Given the arm reaching far right with 150 N
    When the structure is solved
    Then the left foot is inactive with zero reaction, the right foot carries the moment through its sole centre of pressure and the other scenarios keep both feet down

  @id-shoulder-moment
  @level-quick
  @mode-differential
  Scenario: The shoulder moment is load times lever arm, counter-clockwise positive
    Given the arm reaching left and right and hanging
    When the shoulder moment is read
    Then it equals the hand load times its lever arm plus the arm weight times its lever arm, positive left, negative right, zero hanging

  @id-joint-consistency
  @level-quick
  @mode-differential
  Scenario: A joint load equals the resultant of its subtree
    Given the arm reaching left
    When the joint load of the trunk is read
    Then it equals the weights of trunk, head and arm plus the hand load

  @id-clinical-notes
  @level-quick
  @mode-differential
  Scenario: Anatomical values are not clinical
    Given an anatomical rig
    When the notes are read in English and German
    Then they state that joint values are simplified rigid-segment resultants, not clinically validated
