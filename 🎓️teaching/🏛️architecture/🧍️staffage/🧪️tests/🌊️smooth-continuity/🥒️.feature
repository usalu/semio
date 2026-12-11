@capability-staffage-smooth-continuity
@oracle-three-staffage-smooth-continuity
@comparison-ordered-json-v1
Feature: Smooth keys have continuous velocity
  A key with ease `smooth` starts a cubic Hermite (Catmull-Rom) segment through the neighbouring keys: the tangent at a key is the finite difference
  (v[next] − v[previous]) / (t[next] − t[previous]), wrapping around for looping clips and zero at the ends of non-looping clips. Bone offsets (angles
  in degrees, translations in metres), the authored root and scalar tracks follow this rule; `linear`, `in`, `out` and `step` keep blending the two keys
  by the eased weight. Bounded bone channels limit the shared tangent at each key to respect the joint stops. A looping clip drops a last key at or beyond its duration that repeats the first key. Planted root motion and the central
  differences of the kinematics inherit the continuity.

  THE REFERENCE is three.js `CatmullRomCurve3` (closed, `catmullrom`, tension 0.5), which is the uniform Catmull-Rom spline through the same keys, and `CubicBezierCurve3` for the stopped segments. The owned side states the verdict of every check of the former vitest file (🔬️checks/🟦️.ts); three states the verdict of the same claim computed on its own curves from the raw keys of the fixture.

  @id-key-velocity
  @level-quick
  @mode-differential
  Scenario: Velocity does not jump at a key
    Given the sparse walk with four smooth keys
    When a bone angle is differenced on both sides of every key
    Then the two velocities agree within 0.05 degrees per second

  @id-loop-seam
  @level-quick
  @mode-differential
  Scenario: The loop seam is seamless
    Given a looping clip
    When it is sampled just before and just after its duration
    Then position and velocity agree

  @id-linear-jumps
  @level-quick
  @mode-differential
  Scenario: Linear keys do jump
    Given the same clip with ease linear
    When it is differenced across a key
    Then the velocities differ by more than 1 degree per second

  @id-physical-stops
  @level-quick
  @mode-differential
  Scenario: A smooth mechanical joint approaches its hard stops continuously
    Given a non-looping sequence with a hold at its lower stop and a reversal at its upper stop
    And a hinge, a bounded twist channel and an oblique slider follow the same normalized keys
    When each phase is sampled using cubic Bézier control points derived from the stopped key velocities
    Then each constrained channel follows the reference through every key without crossing either stop
    And an unlimited shaft retains the ordinary cubic trajectory

  @id-sparse-walk-valid
  @level-quick
  @mode-differential
  Scenario: The sparse four-key walk is valid
    Given the sparse four-key walk and the reference walker
    When they are validated and checked by the full pipeline
    Then the sparse walk has four smooth keys and no finding is reported

  @id-catmull-rom-spline
  @level-quick
  @mode-differential
  Scenario: The keys lie on the uniform Catmull-Rom spline
    Given the four smooth keys of the thigh
    When the angle is sampled eighty times over the loop
    Then it matches the uniform Catmull-Rom spline of three.js through the keys within 1e-9 degrees

  @id-planted-root
  @level-quick
  @mode-differential
  Scenario: The planted root is continuous
    Given the planted root of the sparse walk
    When it is differenced on both sides of every key, handover and the seam
    Then the velocities agree within 0.05 m/s

  @id-scalar-tracks
  @level-quick
  @mode-differential
  Scenario: Scalar tracks have a continuous slope
    Given the smooth breathing track of the idle clip
    When it is differenced on both sides of its key times
    Then the slopes agree within 0.01

  @id-transition-at-rest
  @level-quick
  @mode-differential
  Scenario: Non-looping transitions start and end at rest
    Given the transition from the standing pose to the pose with a bag
    When the arm angle is differenced at its start and end and sampled in the middle
    Then both ends are at rest and the middle is the mean of the two poses

  @id-finite-accelerations
  @level-quick
  @mode-differential
  Scenario: Accelerations stay finite
    Given the sparse walk evaluated at every key time
    When the segment accelerations of the kinematics are read
    Then every acceleration is below 60 and the evaluation is deterministic
