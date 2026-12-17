@capability-staffage-front
@oracle-gl-matrix-staffage-front-projection
@comparison-ordered-json-v1
Feature: A component seen from the front keeps its own drawing
  The front geometry of a representation is authored in front coordinates (x across the width from the centre, y up from the floor, metres). A front shape
  follows the bone it is bound to only by the bone's y travel from the rest pose. The elevation stays the rig plane (the section or the side view), so a
  radiator hung on a rear wall is cast with the viewpoint `front` and one against a cut wall with the elevation.

  THE REFERENCE is gl-matrix `mat2d`, an independent forward kinematics of the rig that reads the raw asset documents; the dimensions of the radiator are the EN 442 type 22 catalogue values
  (1000 mm long, 600 mm high, 110 mm above the floor), the extents of the cast are rebuilt from the raw front and elevation shapes (rectangles, polygons, ellipses, paths) carried through the rig, and the cast margin is the one millimetre of paper at the scale of the cast.

  @id-front-follows-y-travel
  @level-quick
  @mode-differential
  Scenario: A front shape follows the y travel of its bone only
    Given a rectangle on the shank and a rectangle on the thigh of the sample figure
    When the stride pose is evaluated in the front elevation
    Then the shank origin travels 0.032767 m higher than the thigh origin relative to the rest pose, the shank rectangle is 0.011917 m higher than the thigh rectangle and neither is moved sideways

  @id-front-drawn-at-every-scale
  @level-quick
  @mode-differential
  Scenario: The radiator and the split air conditioner are drawn from the front at every scale
    Given the panel radiator and the split air conditioner indoor unit
    When the front elevation is evaluated at 1:50, 1:100 and 1:200
    Then every scale draws exactly the front shapes the document authors

  @id-radiator-front-size
  @level-quick
  @mode-differential
  Scenario: The radiator front has its catalogue size
    Given the front outline of the radiator at 1:50 and the rated pose
    When the outline is evaluated
    Then the outline is 1.0 m wide and from 0.11 m to 0.71 m high

  @id-radiator-front-gradient
  @level-quick
  @mode-differential
  Scenario: The upper third of the front plate is warmer than the lower third
    Given the three front regions of the radiator at the rated pose in the heated winter room
    When the thermal field is solved
    Then the upper third is at least the `minSpreadK` of the vectors warmer than the lower third and the regions are ordered from top to bottom

  @id-front-cast-size
  @level-quick
  @mode-differential
  Scenario: A front cast is as wide and as high as the front
    Given a front cast and a side cast of the radiator
    When the casts are exported
    Then the front cast is 1.1 to 1.3 m wide and 0.69 to 0.73 m high and the side cast 0.3 to 0.45 m wide (the radiator, its brackets and the floor line plus the cast margin) and 0.69 to 0.73 m high (the radiator and its brackets, no wall)

  @id-front-plan-mandatory
  @level-quick
  @mode-differential
  Scenario: A representation without front or plan geometry is refused
    Given the sample figure with its 1:100 front drawing emptied
    When the asset is validated
    Then the validator reports `front-empty` at the front geometry of 1:100, and `plan-empty` likewise for an emptied plan, with a German message
