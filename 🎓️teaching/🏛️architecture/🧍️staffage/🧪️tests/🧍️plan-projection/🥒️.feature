@capability-staffage-plan
@oracle-gl-matrix-staffage-plan-projection
@comparison-ordered-json-v1
Feature: A figure seen from above follows its pose
  The plan geometry of a representation is authored in plan coordinates (x ahead, y sideways, metres). A plan shape follows the bone it is bound to only by the
  bone's x travel from the rest pose. A plan capsule with `followTip` stretches: its first end follows the origin of the bone and its second end the tip of the
  bone, so an arm, a leg or a backrest seen from above grows and shortens with the pose. Plan casts are sized to the plan, not to the elevation.

  THE REFERENCE is gl-matrix `mat4`, an independent forward kinematics of the three-dimensional rig that reads the raw asset documents: `R(bone) = R(parent) · R(rest) · R(offset)` with `R = Rw(angle) · Rv(abduction) · Ru(twist)`. A rigid plan shape is carried by the transform the bone gains from its rest pose; the footprints of the vectors are hand-computed from it. The car is measured on its raw authored plan shapes (its bones turn about the lateral axis only), the cast extents are rebuilt from the raw plan and elevation shapes carried through the rig. The plan arm span of the three-dimensional people is bounded by the lateral span of their arm bones (the shapes of the people are lofts and sleeves that the kinematics alone cannot restate), and shapely, whose union measures the evaluated rings, holds the span the subject measures.

  @id-limb-stretch-and-carry
  @level-quick
  @mode-differential
  Scenario: A limb capsule stretches with a stride and the shapes of a child bone follow the parent tip
    Given a capsule of radius 0.08 m on a thigh whose tip travels 0.168573 m ahead at a stride, a rigid capsule on the same bone and a plan triangle bound to the shank
    When the stride pose is evaluated in plan
    Then the capsule reaches 0.228573 m ahead, a rigid capsule on the same bone narrows to 0.074175 m on each side, the triangle is carried by the shank transform and the lateral extent of the capsule stays as authored

  @id-plan-drawn-at-every-scale
  @level-quick
  @mode-differential
  Scenario: The people and the car are drawn from above at every scale
    Given the standing adult, the walking commuter, the seated office worker and the city car
    When the default pose is evaluated at 1:50, 1:100, 1:200 and 1:500
    Then every scale draws exactly the plan shapes the document authors

  @id-plan-arm-span
  @level-quick
  @mode-differential
  Scenario: A person is about half a metre across the arms at every scale that draws arms
    Given the standing adult, the walking commuter and the seated office worker at 1:50 and 1:100
    When the plan shapes of both upper arms are measured
    Then both upper arms are drawn, the span of their union is between 0.36 m and 0.58 m and shapely measures the same span

  @id-plan-car-size
  @level-quick
  @mode-differential
  Scenario: The city car has its true length and width in plan
    Given the city car parked
    When its body shell and all its plan shapes are measured at every scale
    Then the shell is between 3.85 m and 3.95 m long and the car between 1.48 m and 1.95 m wide

  @id-foot-and-shoulders-track-pose
  @level-quick
  @mode-differential
  Scenario: A foot and the shoulders track the pose
    Given the walking commuter at contact and in passing, and the seated office worker typing and leaning back
    When the plan is evaluated
    Then the shoe moves ahead and back by the independent kinematics and the chest moves backwards with the lean

  @id-plan-cast-depth
  @level-quick
  @mode-differential
  Scenario: A plan cast is as deep as the plan
    Given a plan cast of the commuter and of the car and an elevation cast of the car
    When the casts are exported
    Then the plan casts are 0.55 to 0.8 m and 1.68 to 2.05 m deep and the elevation cast 1.4 to 1.6 m
