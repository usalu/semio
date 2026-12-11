@capability-staffage-evaluation
@oracle-mathjs-staffage-chain-state
@comparison-ordered-json-v1
Feature: One three-dimensional chain feeds every view
  Every evaluated state carries the full 3D chain of the rig: the frame of each bone (origin, longitudinal, normal and lateral axes), its tip, the lateral z of every anchor, the root and the
  centre-of-mass kinematics. The elevation, front and plan views are projections of that chain, so a part keeps its size in every view whatever its bones do. `timeS` is the absolute query time and
  `clipTimeS` the wrapped clip phase; accelerations are one-sided near the ends of a clip, so they are continuous there.

  THE REFERENCES are mathjs (the wrap of the clip phase and the interpolation numbers of the vectors) and the solved chain of the rig, whose frames are checked against numpy in `🧊️lateral-spread`; the oracle states what is invariant.

  @id-solved-chain
  @level-quick
  @mode-differential
  Scenario: The state matches the solved chain
    Given the herring gull in every pose
    When the pose is evaluated
    Then every bone frame, tip and anchor z equals the three-dimensional chain and the gliding wing spreads laterally

  @id-parent-solid-unchanged
  @level-quick
  @mode-differential
  Scenario: Rotating a child bone leaves the solid of its parent unchanged
    Given the charcoal grill with its lid solid revolved about a fixed axis bone
    When the vent bone is turned by 70 degrees
    Then the lid has the same extent in the side, front and plan views

  @id-revolved-radius
  @level-quick
  @mode-differential
  Scenario: A revolved part on a laterally offset bone keeps its real radius
    Given the person with the umbrella in every pose
    When the front and plan views are evaluated at 1:50
    Then the umbrella canopy is never wider than the real canopy diameter

  @id-time-and-phase
  @level-quick
  @mode-differential
  Scenario: Absolute time and clip phase are separate
    Given a looping clip queried in its third cycle and a non-looping clip queried after its end
    When the clips are evaluated
    Then the time is the absolute query time and the clip time is the wrapped or clamped phase

  @id-continuous-accelerations
  @level-quick
  @mode-differential
  Scenario: Accelerations are continuous at the ends of a clip
    Given a non-looping transition
    When the accelerations are read just inside and exactly at an end
    Then they differ by less than the acceleration scale of the clip and stay zero outside it

  @id-scrubbing-equals-playing
  @level-quick
  @mode-differential
  Scenario: Scrubbing equals playing
    Given a clip evaluated forwards on one copy of the asset and backwards on another
    When twenty times are compared
    Then both give the same bones at every time

  @id-breathing
  @level-quick
  @mode-differential
  Scenario: Breathing never vanishes
    Given every asset with a respiration
    When the respiration offsets are added to the pose
    Then every driven revolute bone carries the clamped sum of the pose and the respiration offset

  @id-blended-loads
  @level-quick
  @mode-differential
  Scenario: Blended loads keep every component
    Given a load at two scales and a load that only one pose has
    When the loads are blended
    Then every force, moment, position and distributed component is interpolated or faded

  @id-rest-depth
  @level-quick
  @mode-differential
  Scenario: Depth equals the rest depth at rest
    Given the charcoal grill in its cold closed pose
    When the depth of every shape is read in every view
    Then it equals the rest depth

  @id-right-nearer-than-left
  @level-quick
  @mode-differential
  Scenario: The right of the asset is nearer in the elevation when its root sits beside the symmetry plane
    Given the person with the umbrella, whose arms hang on abducted and twisted clavicles
    When the clavicles, the bones whose own z lies in the sagittal frame, are moved by 0.23 m to the left and the right
    Then the elevation depth of the right sleeve is more than 0.4 m nearer than that of the left

  @id-occlusion-order
  @level-quick
  @mode-differential
  Scenario: Occlusion under spread and twist is a deterministic permutation
    Given the herring gull gliding and the parked tower crane
    When the depth order of the front and plan views is computed
    Then it is a deterministic permutation of the authored order and the raised wing tip is nearer than the body

  @id-lateral-rest-z
  @level-quick
  @mode-differential
  Scenario: A lateral rest z on the roots of the limbs changes no extent in the side elevation
    Given the person on crutches, whose limbs hang on clavicles and iliums
    When the clavicles and iliums are moved by 0.2 m to the left and the right and the revolved axes are compensated
    Then the side elevation, the height of the front and the ahead extent of the plan are unchanged in every pose and the lateral extents move
