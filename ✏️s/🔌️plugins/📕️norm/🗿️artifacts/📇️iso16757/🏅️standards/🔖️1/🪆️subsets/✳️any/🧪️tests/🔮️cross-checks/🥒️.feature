@capability-iso16757-1-cross-check
@oracle-iso16757-1-cross-check
@comparison-numerical-v1
Feature: ISO 16757-2 geometry volumes reproduce the third-party cross-checks
  The independent oracle `🔮️oracles/🌐️cross-checks/🐍️.py` (shapely polygon booleans on z-sections integrated with scipy quad, scipy ConvexHull and closed forms) writes the vectors in `shared://🔮️cross-checks/🔣️.json`; the Python adapter projects the blessed quantity of each vector and the Rust adapter evaluates the production solid volume (`evaluate_solid_volume`) of the same geometry, whose Rust form is the derived `shared://🔮️cross-checks/🦀️.rs`, so every row is compared by the feature's profile. A vector is named `volumes/<id>`.
  Primitive volumes are exact closed forms, rotations are rigid, disjoint booleans are summed exactly and overlapping booleans are integrated with a relative quadrature tolerance of 1e-8 of the bounding volume.

  @id-clause-vector
  @level-quick
  @mode-differential
  Scenario Outline: the quantity <quantity> of the vector <vector> of <part> equals the independent oracle value
    Given the clause vector "<vector>" of "<part>"
    When the quantity "<quantity>" is evaluated
    Then it equals the independent oracle value within relative tolerance <tolerance>
    Examples:
      | id | vector | part | quantity | tolerance |
      | box-hull | volumes/box-1x2x3 | ISO 16757-2 7.1 | convexHullVolumeM3 | 1e-9 |
      | solid0 | volumes/box-1x2x3 | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid1 | volumes/cylinder-r1-h2 | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid2 | volumes/sphere-r1.5 | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid3 | volumes/box-2x1x1-rotated-45-about-z | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid4 | volumes/cylinder-r0.5-h3-rotated-90-about-x | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid5 | volumes/union-of-two-unit-boxes-5m-apart | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid6 | volumes/intersection-of-two-unit-boxes-offset-0.5 | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid7 | volumes/difference-unit-box-minus-half-box | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid8 | volumes/union-of-two-unit-spheres-1m-apart | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid9 | volumes/cylinder-with-square-hole | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid10 | volumes/two-boxes-one-rotated-45-about-z | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
      | solid11 | volumes/rotated-cylinder-inside-sphere | ISO 16757-2 7.1 | solidVolumeM3 | 2e-5 |
