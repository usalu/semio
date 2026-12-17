@capability-staffage-member-solid
@oracle-numpy-shapely-staffage-member-solid
@comparison-ordered-json-v1
Feature: A member is a bar drawn in its true foreshortened outline
  A `member` shape is a prismatic bar between two bone-local end points (each carried by the frame of its bone) with a rectangular or circular section. Its outline in the side, front and plan view is the
  projection of the prism, so a diagonal at any 3D orientation is one foreshortened bar, never a bounding rectangle, and it follows its bones in every pose.

  THE REFERENCE is numpy (the bone chain, the section frame and the corners of both end sections in three dimensions) and shapely (the convex hull of the projection, the exact outline of a convex prism). The oracle solves the bone chain of the rig itself; the extents are taken relative to the origin of the bone that carries the member, so the ground contact of the figure does not enter. Extents are rounded to 0.1 micrometre.

  @id-diagonal-bar
  @level-quick
  @mode-differential
  Scenario: A diagonal bar at an arbitrary orientation
    Given a rectangular bar from (0, 0, 0) to (0.4, 0.6, 0.3) metres on the torso in the poses stand, stride-left-forward and carry-bag
    When the three views are evaluated
    Then the outline of each view equals the convex hull of the projected end sections recomputed with numpy and shapely
    And the outline of a thin diagonal has less than half the area of its bounding box

  @id-turned-bone
  @level-quick
  @mode-differential
  Scenario: The bar follows its bone when the bone turns
    Given the same bar on the left arm turned by 140 degrees and spread by 20 degrees
    When the three views are evaluated
    Then the outline equals the oracle for the turned frame in all three views

  @id-two-bones
  @level-quick
  @mode-differential
  Scenario: A bar between two bones follows both
    Given a circular bar from the left arm to the left shank in the poses stand and stride-left-forward
    When the three views are evaluated
    Then each end sits at its own bone and the outline equals the oracle

  @id-depth-order
  @level-quick
  @mode-differential
  Scenario: A member takes part in the depth ordering
    Given a member on the torso in the plan view
    When its depth is ranked
    Then the depth of the member is the nearest point of its end sections

  @id-paper-units-refused
  @level-quick
  @mode-differential
  Scenario: A member is never silently dropped from a nominal symbol
    Given a symbol in paper millimetres whose geometry holds a member
    When the symbol is evaluated
    Then the evaluation is refused with a named error

  @id-depiction-extent
  @level-quick
  @mode-differential
  Scenario: A member is drawn through the depiction in every view
    Given the diagonal rectangular bar on the torso at 1:50
    When it is depicted in the dark-line and the light-solid mode in the three views
    Then the drawn path has the width and the height of the oracle hull

  @id-labrador-head
  @level-quick
  @mode-differential
  Scenario: A member on the head of the labrador is drawn in the front and the plan
    Given a cranium and a muzzle member on the head of the labrador
    When the poses standing-alert and sniffing-head-down are evaluated and depicted
    Then both parts have a polygon of more than eight points, a width and a height above one centimetre and are painted
