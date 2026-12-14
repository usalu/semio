@capability-staffage-path-flattening
@oracle-three-staffage-path-flattening
@comparison-ordered-json-v1
Feature: Paths flatten to polylines within 0.5 millimetres
  An SVG path (M L H V C S Q T A Z, absolute and relative, y up, metres) becomes closed rings or open polylines. Straight commands keep their exact vertices.
  Cubic and quadratic Béziers are subdivided adaptively, elliptical arcs by the angle whose sagitta is below the tolerance, so that every flattened
  point lies on the analytic curve and every analytic point lies within 0.0005 m of the polyline.

  THE REFERENCE is three.js: `CubicBezierCurve`, `QuadraticBezierCurve` and `EllipseCurve` sampled densely; the test measures the distance both ways.

  The owned flattening asserts the distance both ways against three.js inside the subject; the oracle restates three.js' own endpoints and arc length of every analytic curve, which the flattened ring must reproduce (endpoints exactly, length to a centimetre).

  @id-curves-within-tolerance
  @level-quick
  @mode-differential
  Scenario: Cubic, quadratic and arc paths stay within 0.5 mm of the analytic curve, both ways
    Given the curve paths of the fixture, a cubic bump, smooth continuations, quadratics and elliptical arcs among them
    When each is flattened
    Then no point of the dense reference curve is farther than 0.5 mm from the polyline, every flattened point lies on the analytic curve, the ring has more than three points, and its endpoints and length are those of three.js

  @id-tolerance-constant
  @level-quick
  @mode-differential
  Scenario: The 0.5 mm constant is the tolerance of the fixture
    Given the flatten tolerance constant of the module
    When it is compared with the tolerance of the fixture
    Then they are equal

  @id-exact-vertices
  @level-quick
  @mode-differential
  Scenario: Straight commands keep their exact vertices
    Given "m 0 0 l 2 0 l 0 1 z" and "M 0 0 L 2 0 L 2 1 Z" among the straight paths of the fixture
    When both are flattened
    Then both give the ring (0, 0), (2, 0), (2, 1), closed, and every straight path gives the rings and the closed flag of the fixture

  @id-invalid-rejected
  @level-quick
  @mode-differential
  Scenario: Invalid path data is rejected
    Given the invalid paths of the fixture
    When each is flattened
    Then flattening throws invalid path data
