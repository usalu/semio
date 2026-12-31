@capability-staffage-body-shape
@oracle-shapely-staffage-body-shape
@comparison-staffage-geometry-mm-v1
Feature: A body shape is the projection of its body solids in the side elevation, the front elevation and the plan at every pose
  A part that is neither a prism nor a body of revolution nor a loft (a channelled, arched leaf with a waved margin, a fan of leaves, a carved shell)
  cannot be stated as a profile. The `body` shape states no geometry of its own: it names body solids of the volume of its scale, and `evaluate` carries
  those solids with the frames that pose them (their bone, the blend of their skin weights, every copy of a `repeat`) and draws the union of what they
  cast in each view. Drawing and body are one definition, so the silhouette guard holds in every pose by construction. Like the `member` and the `loft`
  it has no planar geometry and no `solid`.

  THE REFERENCES are shapely with numpy (the union of the hulls of the projected solids, placed by the hand-written basis of the bone, with no knowledge of the
  kernel mesh) and python-jsonschema for the schema verdicts; the posed solids of the silhouette guard are judged by the subject against their own triangles and the
  oracle states the outcome the feature demands; the numbers of the vectors are hand-computed.

  @id-hand-vectors
  @level-quick
  @mode-differential
  Scenario: The hand-computed vectors give the extents, the areas and the rings of the body in the three views
    Given a box, a tetrahedron, a capsule, a repeated box and a skinned box added to the body of the sample figure at 1:100 and shapes that name them
    When the rest pose and the stride pose are evaluated in the side elevation, the front elevation and the plan
    Then every extent, area and number of rings equals the hand-computed number relative to the pelvis origin

  @id-shapely-union
  @level-quick
  @mode-differential
  Scenario: A third-party geometry library builds the same outlines from the triangles
    Given the meshes of the named solids placed by numpy with the hand-written basis of the bone
    When shapely unites their projected triangles in each view
    Then its bounds and its area equal those of the evaluation

  @id-guard-lattice
  @level-quick
  @mode-differential
  Scenario: The drawing is the body the silhouette guard reads, in every pose
    Given the shapes in every pose of the sample figure, the repeated and the skinned solid among them
    When the triangles of the posed solids of the guard are projected to the three views
    Then the box of every shape is the box of those triangles and every point of a lattice is inside the drawing exactly where it is inside a triangle

  @id-one-body
  @level-quick
  @mode-differential
  Scenario: The three views are one body
    Given the shapes in every pose of the sample figure
    When the three views are evaluated
    Then the height range of the side and front elevations, the forward range of the side elevation and the plan and the lateral range of the front elevation and the plan are equal

  @id-nearest-depth
  @level-quick
  @mode-differential
  Scenario: The paint depth of a body shape is its nearest point
    Given the shape at rest and in the stride
    When the depth that ranks the shape in the front and in the plan is read
    Then it is the foremost and the highest vertex of its solids, at rest by the rest frames

  @id-outline-built-once
  @level-quick
  @mode-differential
  Scenario: The outline of a pose is built once
    Given a pose evaluated twice
    When the shapes of a view are read
    Then the second evaluation returns the very rings of the first, and another pose builds its own

  @id-scale-copies
  @level-quick
  @mode-differential
  Scenario: Two scales that draw the same solids are copies, two that draw different solids are not
    Given two representations whose body shapes name solids of the same names
    When they are compared with the solids of their own volumes
    Then they are identical where the solids are the same geometry and distinct where they differ

  @id-refused-bodies
  @level-quick
  @mode-differential
  Scenario: A body shape that cannot be drawn from the body is refused
    Given a body shape that names an unknown solid, a solid of another bone, a solid twice, no solid, a solid hint or planar geometry
    When it is validated and checked against the schema
    Then the validator reports body-of, body-of-bone, body-of-repeated, body-solid or shape-field at the shape, ajv rejects what the schema can express, and evaluate throws BodyShapeError in both languages for an unknown solid

  @id-named-refusals
  @level-quick
  @mode-differential
  Scenario: A symbol has no body shape
    Given a symbol with a body shape
    When it is evaluated or validated
    Then evaluate throws BodyShapeError in both languages and the validator reports body-in-symbol

  @id-skin-blend
  @level-quick
  @mode-differential
  Scenario: A skinned solid follows the blend of its skin weights
    Given the skinned box shared half and half by the thigh and the shank
    When the stand pose and the stride pose are evaluated
    Then its elevation area is 0.01 and its outline moves when the shank swings

  @id-rest-depth
  @level-quick
  @mode-differential
  Scenario: The rest depth follows the rest frames
    Given every shape of the stand pose
    When the depth of the pose is compared with the depth by the rest frames
    Then they differ exactly by the root movement in the elevation, the front and the plan

  @id-vectors-accepted
  @level-quick
  @mode-differential
  Scenario: The shapes of the vectors are accepted
    Given the sample figure with the solids and the shapes of the vectors
    When the schema and the validator judge it
    Then the schema accepts it and no body, shape-field or evaluation finding is reported

  @id-bent-twig
  @level-quick
  @mode-differential
  Scenario: A bent twig keeps true cross sections
    Given a thin round loft that bends to and fro about the X axis of its node
    When the kernel meshes it
    Then every ring is the circle of the twig about its section, carried from the first one without twist as numpy carries it
