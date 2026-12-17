@capability-staffage-rig
@oracle-gl-matrix-staffage-rig
@comparison-floating-point-v1
Feature: A rig is solved parent-first into world transforms
  A bone's local frame has its origin at the joint and +x along the bone; its transform in the parent frame is translate(rest) · rotate(rest angle +
  offset). The root bone hangs from the root placement (x, y, angle). Revolute offsets are clamped to [minDeg, maxDeg]; prismatic offsets are projected
  on the axis and clamped to [minM, maxM]; fixed joints ignore offsets. A missing parent, a cycle or several roots are errors.

  THE REFERENCE is gl-matrix `mat2d`, which uses the same [a b c d tx ty] layout: the oracle composes the chain with `mat2d.multiply`/`rotate`/`translate`, applies and inverts the affines with `mat2d` and `vec2`, and d3-hierarchy `stratify` decides which rigs are trees. The hand-computed vectors of the fixture are asserted by the subject as well.

  @id-named-cases
  @level-quick
  @mode-differential
  Scenario: Two-link arms at the named placements, offsets and joint limits
    Given a shoulder of 1 m and an elbow of 0.5 m, a slider and a plate, placed at the roots of the fixture
    When the offsets are applied, the elbow bent by 90 degrees, 200 degrees offered to a shoulder limited to ±90 degrees and the prismatic travel clamped and projected
    Then the origin, the tip and the world angle of every bone are the hand-computed vectors of the fixture and the chain of mat2d

  @id-random-chain
  @level-quick
  @mode-differential
  Scenario: A chain of offsets and a root placement agrees with gl-matrix
    Given offsets of 33 and 71 degrees and a slider travel of 0.13 m at the root (0.7, -0.2, 17 degrees)
    When the world affine of the slider is solved
    Then it equals the product of mat2d translations and rotations

  @id-affine-algebra
  @level-quick
  @mode-differential
  Scenario: Affine matrices compose, apply and invert
    Given the matrices of the fixture
    When they are composed, applied to a point and inverted
    Then the composition and the point are the fixture results, a matrix times its inverse is the identity and a singular matrix is refused

  @id-parent-first
  @level-quick
  @mode-differential
  Scenario: Bones are ordered parent-first and broken rigs are rejected
    Given the rig reversed, with a missing parent, with a parent on the root, with a cycle and with a second root
    When the bones are ordered
    Then every parent precedes its children and each broken rig is refused
