@capability-staffage-lateral-spread
@oracle-numpy-shapely-staffage-lateral-spread
@comparison-staffage-geometry-mm-v1
Feature: A bone spreads sideways in the front and the top view
  The sagittal rig only knows forward and up, so a wing spread sideways, an arm raised sideways or a leg straddled would not read in the front and plan views.
  A pose or clip key may give a revolute bone `abductionDeg`: after its own sagittal rotation the bone turns out of the sagittal plane about its normal (positive
  towards the left of the asset, +z), added down the chain like `angleDeg`. A point at distance s along the bone is then s·sin φ to the left and keeps s·cos φ of its
  sagittal reach; the children ride on the spread bone. Only the front and plan views move: a shape follows the displacement of the origin of its bone, and a
  `followTip` rect or poly stretches from the displacement of the origin to that of the tip. The elevation is the sagittal pose and never changes.

  THE REFERENCE is numpy rotation matrices for the three-dimensional chain and shapely for the extents; the validator rules are restated as JSON Schema and decided by python-jsonschema; the hand-computed numbers of the vectors are read by the oracle. Chain positions are compared in units of 0.5 micrometres, so that the 1 mm tolerance of the comparison profile keeps the 5e-7 m of the former closeness check.

  @id-extent-vectors
  @level-quick
  @mode-differential
  Scenario: The extents of the vectors are the hand-computed ones
    Given the sample figure in the poses arm-60, foot-90 and straddle-90, at rest and half way to arm-60
    When the elevation, the front and the plan are evaluated
    Then every stated extent edge is within 1 mm of the hand-computed number: an arm spread 60 degrees reaches 0.519615 m sideways and ends 0.3 m higher, children ride on a spread parent, a bone along the viewing axis grows outwards, and clips interpolate the spread

  @id-matrices-follow-spread
  @level-quick
  @mode-differential
  Scenario: The bone matrices move with the spread
    Given the sample figure with the left arm spread 60 degrees
    When the rig is solved with and without the spread
    Then the tip of the arm is at 0.88 m flat and 1.18 m spread, as numpy solves the chain

  @id-no-frames-without-spread
  @level-quick
  @mode-differential
  Scenario: A spread of zero is the sagittal pose
    Given a pose without spread and a pose whose arm has an abduction of 0
    When the frames are solved and the views are evaluated
    Then no frames are returned and the extents of both are equal

  @id-chain-hand-computed
  @level-quick
  @mode-differential
  Scenario: The chain is at the hand-computed projected and lateral positions
    Given the displacement vectors of the arm, the foot and the shank
    When the three-dimensional frames are solved
    Then origin and tip are at the hand-computed x, y and lateral z

  @id-chain-numpy
  @level-quick
  @mode-differential
  Scenario: numpy solves the same three-dimensional chain
    Given the spread poses of the vectors
    When numpy solves the chain with rotation matrices
    Then origin and tip of every spread bone equal the solved frames

  @id-extents-shapely
  @level-quick
  @mode-differential
  Scenario: shapely measures the same extents
    Given the spread poses of the vectors
    When shapely measures the stretched and rotated rectangles of the front and the plan
    Then the extents equal those of the evaluation within 1 mm

  @id-spread-limits
  @level-quick
  @mode-differential
  Scenario: The spread is bounded to the joints that can take it
    Given a pose that spreads the left arm on a revolute, a fixed and a prismatic joint, up to 60, 180 and 190 degrees
    When the asset is validated
    Then a revolute joint accepts up to 180 degrees and fixed and prismatic joints and larger angles are refused

  @id-loop-closing-spread
  @level-quick
  @mode-differential
  Scenario: A looping clip closes its spread and twist
    Given the looping walk clip whose closing key differs in abductionDeg or twistDeg
    When the asset is validated
    Then the closing key is refused in both fields

  @id-bone-z-extents
  @level-quick
  @mode-differential
  Scenario: A bone beside the symmetry plane pivots about its own lateral position
    Given the sample figure whose arm bone sits 0.25 m to the left of the symmetry plane
    When the arm is evaluated unspread and spread 60 degrees
    Then the unspread shapes keep their authored placement, the spread ones pivot about 0.25 m and the elevation of a chain without spread is untouched by z

  @id-bone-z-limits
  @level-quick
  @mode-differential
  Scenario: A bone outside half of the lateral dimension is refused
    Given bones at 0.25 m, 0.6 m and -0.6 m beside the symmetry plane
    When the asset is validated
    Then a bone beyond half of the lateral dimension plus its tolerance, on either side, is refused

  @id-herring-gull-wings
  @level-quick
  @mode-differential
  Scenario: The herring gull spreads its wings in soaring and landing
    Given the herring gull in the soaring and landing poses
    When the front and plan views are evaluated
    Then the wing tips are wider than the standing bird in both views and the near and far wing are mirrored
