Feature: Real-time pose sampling of staffage figures
  A language-agnostic specification of the figure sampler.

  Scenario: Baking
    Given a staffage asset with clips
    When every clip is baked at 60 samples per second
    Then each clip has ceil(duration x 60) + 1 uniformly spaced frames from 0 to the duration
    And a table row is the kernel's world matrix of a rigid node or world(joint) x inverseBind of a skin joint
    And root travel is removed unless asked for: an in-place bake removes the horizontal court path and reports it as the clip's travel, so adding the travel back reproduces the authored clip

  Scenario: Mirror image
    When a clip is baked mirrored
    Then every left bone follows the motion of its right partner mirrored in the figure's left, the lateral travel is negated, and the rest pose is its own mirror image
    And mirroring twice returns the clip

  Scenario: Static poses and a spinning ball
    When a pose of a prop is baked
    Then it is two identical frames equal to the kernel pose, and a lowered net equals the net clip shifted by the difference of the two poses
    When the rest rows of a ball are turned about its centre by a quaternion
    Then they equal the kernel pose of the spin bone at the same angle

  Scenario: Sampling
    When a figure is sampled between two baked frames
    Then every bone is within one millimetre of the kernel pose of that time
    And a looping clip repeats with its period
    And a crossfade of weight w is the linear blend of the two sampled poses

  Scenario Outline: Placement
    Given a figure at <x>, <y>, <z> facing the yaw <yaw>
    Then its matrix equals three.js translation(x, y, z) times rotation about y by pi/2 - yaw
    And the figure's ahead points along (cos yaw, 0, sin yaw) and its left along (-sin yaw, 0, cos yaw) negated

    Examples:
      | x    | y   | z    | yaw  |
      | 0    | 0   | 0    | 0    |
      | 3.2  | 0   | -1.1 | 0.7  |
      | -6   | 0.4 | 2    | -2.4 |

  Scenario: Cost
    When twelve figures are sampled for a frame
    Then the median time is below 2.7 ms (a phone at one sixth of desktop speed still holds 60 frames per second)
    And no memory is allocated per frame

  Scenario: Cache, progress and cancellation
    Then equal requests return one prepared figure and one baked clip
    And progress rises to 1
    And an aborted bake rejects with the signal's reason and leaves nothing cached

  Scenario: Compiled player delivery
    Given a player compiled to a portable neutral document with its material identities
    When that document is transferred as JSON and loaded independently of the authoring asset
    Then its mirrored and original clip tables match the authored player
    And transforming a hand with three.js yields the same world point

  Scenario: Court travel and local pelvis motion recompose the original performance
    Given a grounded player brakes into the approach jump
    When the baked court translation is applied to every local model row
    Then every depicted bone returns to its authored world position at every frame
    And the pelvis retains the local motion of absorbing the step
