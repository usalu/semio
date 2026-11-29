@capability-staffage-body-shape
Feature: A body shape is the projection of its body solids in the side elevation, the front elevation and the plan at every pose
  A part that is neither a prism nor a body of revolution nor a loft (a channelled, arched leaf with a waved margin, a fan of leaves, a carved shell)
  cannot be stated as a profile. The `body` shape states no geometry of its own: it names body solids of the volume of its scale, and `evaluate` carries
  those solids with the frames that pose them (their bone, the blend of their skin weights, every copy of a `repeat`) and draws the union of what they
  cast in each view. Drawing and body are one definition, so the silhouette guard holds in every pose by construction. Like the `member` and the `loft`
  it has no planar geometry and no `solid`.

  THE REFERENCES are shapely with numpy (the union of the projected triangles of the kernel meshes, placed by the hand-written basis of the bone, with no
  knowledge of the connectivity of the mesh), the posed solids of the silhouette guard themselves (their box and a lattice of points against their triangles) and ajv for the
  schema; the numbers of the vectors are hand-computed.

  Scenario: The hand-computed vectors give the extents, the areas and the rings of the body in the three views
    Given a box, a tetrahedron, a capsule, a repeated box and a skinned box added to the body of the sample figure at 1:100 and shapes that name them
    When the rest pose and the stride pose are evaluated in the side elevation, the front elevation and the plan
    Then every extent, area and number of rings equals the hand-computed number relative to the pelvis origin

  Scenario: A third-party geometry library builds the same outlines from the triangles
    Given the meshes of the named solids placed by numpy with the hand-written basis of the bone
    When shapely unites their projected triangles in each view
    Then its bounds and its area equal those of the evaluation

  Scenario: The drawing is the body the silhouette guard reads, in every pose
    Given the shapes in every pose of the sample figure, the repeated and the skinned solid among them
    When the triangles of the posed solids of the guard are projected to the three views
    Then the box of every shape is the box of those triangles and every point of a lattice is inside the drawing exactly where it is inside a triangle

  Scenario: The three views are one body
    Given the shapes in every pose of the sample figure
    When the three views are evaluated
    Then the height range of the side and front elevations, the forward range of the side elevation and the plan and the lateral range of the front elevation and the plan are equal

  Scenario: The paint depth of a body shape is its nearest point
    Given the shape at rest and in the stride
    When the depth that ranks the shape in the front and in the plan is read
    Then it is the foremost and the highest vertex of its solids, at rest by the rest frames

  Scenario: The outline of a pose is built once
    Given a pose evaluated twice
    When the shapes of a view are read
    Then the second evaluation returns the very rings of the first, and another pose builds its own

  Scenario: Two scales that draw the same solids are copies, two that draw different solids are not
    Given two representations whose body shapes name solids of the same names
    When they are compared with the solids of their own volumes
    Then they are identical where the solids are the same geometry and distinct where they differ

  Scenario: A body shape that cannot be drawn from the body is refused
    Given a body shape that names an unknown solid, a solid of another bone, a solid twice, no solid, a solid hint or planar geometry
    When it is validated and checked against the schema
    Then the validator reports body-of, body-of-bone, body-of-repeated, body-solid or shape-field at the shape, ajv rejects what the schema can express, and evaluate throws BodyShapeError in both languages for an unknown solid

  Scenario: A symbol has no body shape
    Given a symbol with a body shape
    When it is evaluated or validated
    Then evaluate throws BodyShapeError in both languages and the validator reports body-in-symbol
