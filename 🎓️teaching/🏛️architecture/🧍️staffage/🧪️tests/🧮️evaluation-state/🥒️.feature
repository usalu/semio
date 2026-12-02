@capability-staffage-evaluation
Feature: One evaluated state feeds every view
  `evaluate(asset, query)` returns the world-space state of a pose, a clip at any time or a transition: bone transforms, shapes flattened to rings (capsule ≥ 24,
  ellipse ≥ 32 points), anchors, contacts, loads as world forces, thermal inputs, bounds and kinematics. Distributed loads become eight equivalent point forces at
  the midpoints of eight equal sub-segments, so their resultant and centroid are exact. Load tracks scale loads. The result is a pure function of the input:
  evaluating twice gives bit-identical state. The mean centre-of-mass velocity of a planted looping clip equals advanceM / duration.

  Scenario: A distributed load is converted to eight resultants
    Given 100 N/m over 0.4 m of the torso
    When the pose is evaluated
    Then eight forces act at the sub-segment midpoints and sum to 40 N

  Scenario: Unknown ids are reported clearly
    Given an unknown pose id
    When the pose is evaluated
    Then an error names the asset and the poses it has

  Scenario: A ground projection follows horizontal travel without lifting or turning
    Given a planar ground contour bound to a moving bone
    When a walking clip is evaluated at the fixture times
    Then its rest contour follows the bone horizontal displacement in each view

  Scenario: Catalog watercolor contact washes are authored at the floor
    Given the fixture animals, jumping child and traveling bus in Aquarell
    When their authored washes are drawn through their clips at each scale
    Then the upper edge stays near the floor at the same height through every frame
    And traveling figures carry their washes horizontally

  Scenario: Standalone placement restores travel to an in-place clip
    Given a clip drawn in the actor frame with an authored forward and lateral speed
    When its actor and world evaluations are compared through several rounds
    Then bones, anchors and centre of mass translate with its absolute world travel
    And the ground line in each elevation remains on the plane of travel
    And a one-shot clip holds its endpoint outside its playable interval
