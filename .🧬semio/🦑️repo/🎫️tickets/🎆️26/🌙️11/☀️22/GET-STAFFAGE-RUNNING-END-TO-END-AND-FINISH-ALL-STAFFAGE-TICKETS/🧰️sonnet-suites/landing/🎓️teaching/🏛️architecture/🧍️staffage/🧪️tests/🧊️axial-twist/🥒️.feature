@capability-staffage-axial-twist
@oracle-numpy-shapely-staffage-axial-twist
@comparison-ordered-json-v1
Feature: A bone twists about its own axis in the side, front and top view
  A pose or clip key may give a revolute bone `twistDeg`: the bone and its subtree turn about the bone's own longitudinal axis, accumulating down the chain. For a bone
  pointing up this is a yaw: a crane slews, an office chair swivels, a bicycle steers. Positive twist turns the local +y axis of the bone towards the right of the asset,
  so a bone pointing up turns counter-clockwise seen from above. The side view (elevation), the front view and the top view (plan) are the orthographic projections of
  the same three-dimensional chain, so a jib that slews 60 degrees is half as long in the side view and reaches 0.87 of its length sideways in front and plan.

  THE REFERENCE is numpy rotation matrices for the three-dimensional chain and shapely for the extents (🐍️.py); the hand-computed numbers of `🧫️fixtures/🧊️axial-twist` answer the vector scenarios, the subject snaps to them inside the tolerance of 1 mm for extents and 5e-6 for frames.

  @id-vector-extents
  @level-quick
  @mode-differential
  Scenario: The vectors of the twisted figure, the shank, the full turns, the clips and the solids hold
    Given the sample figure with the torso twisted 45, 90 and 180 degrees, a shank twisted, a joint declaring whole turns, a transition half way and the solids on twisted and tilted frames
    When the three views are evaluated
    Then the extents of every named shape equal the hand-computed ones to 1 mm and the rings match in count, vertices and area (a twisted torso turns the forward arm, twists accumulate, clips interpolate, a solid projects to one outline)

  @id-frame-positions
  @level-quick
  @mode-differential
  Scenario: A twisted bone is at the hand-computed projected and lateral position
    Given the arm at a torso twist of 45, 90, 180, 270 and 360 degrees
    When the frames of the chain are solved
    Then no frames exist when no bone is twisted and origin, tip and depth equal the hand-computed ones to 5e-6

  @id-twist-accumulation
  @level-quick
  @mode-differential
  Scenario: Twists accumulate down the chain
    Given a torso twisted 30 degrees and a head twisted 60 degrees
    When the head frame is solved
    Then it equals the head of a torso twisted 90 degrees

  @id-validator-limits
  @level-quick
  @mode-differential
  Scenario: The twist is bounded to the joints that can take it
    Given a pose that twists a bone
    When the asset is validated
    Then a revolute joint accepts up to 180 degrees unless it declares twistMinDeg and twistMaxDeg, and fixed and prismatic joints and larger angles are refused

  @id-numpy-shapely-chain
  @level-quick
  @mode-differential
  Scenario: A third-party library recomputes the same chain and extents
    Given the poses of the vectors
    When numpy solves the three-dimensional chain and shapely measures the shapes
    Then the bone positions and the extents equal the evaluation to six decimals

  @id-tower-crane
  @level-quick
  @mode-differential
  Scenario: The tower crane slews its jib
    Given the tower crane in the parked weathervane pose
    When the three views are evaluated
    Then the jib is foreshortened to 55 cos 60 degrees in the side view, reaches 55 sin 60 degrees sideways and the other poses stay unslewed
