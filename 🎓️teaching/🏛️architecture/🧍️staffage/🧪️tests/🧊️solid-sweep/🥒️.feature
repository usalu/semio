@capability-staffage-solid-sweep
@oracle-gl-matrix-staffage-solid-sweep
@comparison-staffage-sweep-extent-v1
Feature: The sweep of an extruded solid is required and never defaulted
  An extruded solid sweeps its profile along the bone-local axis `sweep`: `w` (lateral) puts the profile in the (u, v) plane of the bone as every elevation shape is authored, `v` (the bone normal) puts it in the (u, w) plane. A missing sweep used to be drawn like `v`, so the front and plan views of every part without the member were transposed. There is no default any more:
  `evaluate` and the multiview resolver throw `SolidSweepError`, the semantic validator reports `solid-sweep`, and the JSON Schema requires the member.

  THE REFERENCE is gl-matrix, which carries the swept profile through the hand-written basis of the thigh bone, and ajv for the schema. Subject and oracle both answer the extents in metres (compared within 10 micrometres) and whether they equal the hand-computed vector.

  @id-sweep-placements
  @level-quick
  @mode-differential
  Scenario: Sweep w, sweep v and the transverse profile swept along u
    Given a 0.45 m by 0.05 m profile on a hanging thigh swept laterally from -0.2 m to 0.3 m, along the bone normal, and a transverse profile swept along u
    When the front and plan views are evaluated
    Then the sweep w front is 0.5 m wide by 0.45 m high, sweep v is 0.05 m wide by 0.45 m high and every extent equals the vector and the gl-matrix recomputation

  @id-lateral-rest
  @level-quick
  @mode-differential
  Scenario: The lateral span of sweep w is a rest position of the asset
    Given the same profile on a thigh that the rig places 0.1 m left of the centre plane
    When it is swept laterally from -0.2 m to 0.3 m and the front and plan views are evaluated
    Then the part still spans -0.2 m to 0.3 m of the asset, and the same profile swept along the bone normal sits 0.1 m to the left with its bone

  @id-paint-depth
  @level-quick
  @mode-differential
  Scenario: The paint depth of a swept solid follows its sweep
    Given a profile on a hanging thigh swept along u, along v and along w
    When the depth that ranks the shape in the front and in the plan is read
    Then it is the nearest point of the profile placed in the plane of its sweep at the middle of its span, as gl-matrix carries it

  @id-distinct-sweeps
  @level-quick
  @mode-differential
  Scenario: Sweep w and sweep v are never transposed silently
    Given the same profile swept along w and along v
    When the front and plan views are evaluated
    Then their maximal x extents differ by more than 0.1 m in both views

  @id-refused-sweeps
  @level-quick
  @mode-differential
  Scenario: A missing or unknown sweep is refused
    Given an extruded solid without sweep, or with an unknown axis, and one solid per orthogonal sweep
    When it is evaluated, resolved to views, validated or checked against the schema
    Then evaluate and the resolver throw SolidSweepError naming the asset, the shape and the viewpoint in both languages, the validator reports solid-sweep at the sweep and ajv rejects the document, while all three orthogonal sweeps are accepted

  @id-surface-carrier
  @level-quick
  @mode-differential
  Scenario: A surface carrier keeps its physical taper and stays out of the structure
    Given a massless visual leaf at the same origin and full length as a rig segment
    When its tapered profile is projected into the front drawing and plan
    Then its extents follow the same physical taper over the entire carrier length, the leaf is excluded from structural members and adding a child to the surface leaf fails semantic validation
