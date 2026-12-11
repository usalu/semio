@capability-staffage-structure-projection
@oracle-numpy-staffage-structure-projection
@comparison-ordered-json-v1
Feature: Three-dimensional statics and the projection of forces and moments
  Forces, supports, reactions, joint loads and member cuts are solved in physical metres and newtons (x ahead, y up, z the asset's left, a left-handed triple). Side elevation, front elevation and plan only project the result.
  The numpy oracle in 🐍️.py converts explicitly to a right-handed frame (points and forces (x, y, -z), moments (-mx, -my, mz)) and derives the three cameras from the physical position of the viewer.


  THE REFERENCE is numpy. It solves the supports of the balcony, the crane, the leaning person and the curtain wall by least squares in a right-handed frame, checks equilibrium by the wrench of the loads and derives the cameras from the viewer position. The subject runs the owned solver, projection and depiction and every check of the former vitest groups; the verdict of a scenario is one boolean per named statement.

  @id-balcony-lateral
  @level-quick
  @mode-differential
  Scenario: A balcony with a lateral load
    Given a 2 m cantilever fixed at the wall with a 1000 N downward and a 300 N lateral tip load
    When the structure is solved
    Then the wall reacts +1000 N up, -300 N laterally, 2000 N·m about z and 600 N·m about y
    And the member carries a lateral shear of -300 N, a lateral bending moment of -300·(2 - s) N·m and no torsion
    And all six residual components vanish
    And the out-of-plane moment is a curl of 2000 in the side elevation, -600 in plan and none in front

  @id-crane-slewed
  @level-quick
  @mode-differential
  Scenario: A crane slewed by 90 degrees
    Given a mast with a twist of 90 degrees carrying a jib and a hook load
    Then the jib points along the lateral axis and the base moment is about the forward axis
    And the jib bends by the full lever arm although its side projection is a point

  @id-lean-lateral
  @level-quick
  @mode-differential
  Scenario: A person leaning sideways
    Given a body whose torso is spread 20 degrees to the left on two feet
    Then the feet share the weight by the lever rule in the lateral direction and the shoulder joint carries a moment about the forward axis
    And the centre of mass moves sideways and loads the leaning side more

  @id-tied-canopy-lateral
  @level-quick
  @mode-differential
  Scenario: A tied canopy under a lateral wind load
    Given a canopy on a wall pin and a tie rod with a lateral wind force
    When the structure is solved
    Then the pin takes the lateral force, the rod none, the lateral moment stays unbalanced and the solver says so
    And the in-plane tie force is unchanged by the lateral component

  @id-curtain-wall-bay
  @level-quick
  @mode-differential
  Scenario: A curtain-wall bay under wind suction
    Given a mullion restrained at the head in three directions and at the base laterally under suction
    Then only lateral reactions arise and they equal the numpy and the hand values
    And the suction moment is a curl in the front elevation and a double arrow in the side elevation and plan

  @id-projection-vectors
  @level-quick
  @mode-differential
  Scenario: The projection of vectors against numpy cameras
    Given eight force and moment vectors
    When they are projected into side elevation, front elevation and plan
    Then the in-plane part, the component along the line of sight and the curl equal the camera derived from the viewer position
    And |v|² = in-plane² + out-of-plane² in every view

  @id-supports-split
  @level-quick
  @mode-differential
  Scenario: Supports split per physical contact
    Given twelve assets and three converging poses
    When the structure is solved
    Then the reactions of every physical contact sum to the weight and the load in all six components and converged poses state no failure
    And collinear supports name the tipping axis and spanning supports do not

  @id-member-scalars
  @level-quick
  @mode-differential
  Scenario: Member scalars are the same in every view
    Given seven poses of assets with structure
    When forces and moments are depicted in side elevation, front elevation and plan
    Then axial force, shear, stress and moment of every bone are identical in the three views

  @id-one-load-case-three-views
  @level-quick
  @mode-differential
  Scenario: One load case, three views
    Given a balcony with an added lateral wind force and a leaning person
    Then a magnitude is identical in every view, a component along the line of sight is a dot or cross with its value, the legends and the load case do not depend on the view
    And the invariant peak of every member reads alike in the views that draw it

  @id-arrow-shape
  @level-quick
  @mode-differential
  Scenario: An arrow keeps its shape wherever it stands on the sheet
    Given a force arrow of one direction, length and width
    When it is drawn at another place of the sheet, as the free body is behind a wider label column of another language
    Then every point keeps its offset from the tip to the last bit, so the upper edge of the drawing and with it the place of every shape are the same in every language
