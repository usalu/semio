@capability-staffage-evaluation
@oracle-mathjs-staffage-chain-state
@oracle-ajv-staffage-evaluation-state
@comparison-ordered-json-v1
Feature: One evaluated state feeds every view
  `evaluate(asset, query)` returns the world-space state of a pose, a clip at any time or a transition: bone transforms, shapes flattened to rings (capsule ≥ 24,
  ellipse ≥ 32 points), anchors, contacts, loads as world forces, thermal inputs, bounds and kinematics. Distributed loads become eight equivalent point forces at
  the midpoints of eight equal sub-segments, so their resultant and centroid are exact. Load tracks scale loads. The result is a pure function of the input:
  evaluating twice gives bit-identical state. The mean centre-of-mass velocity of a planted looping clip equals advanceM / duration.

  THE REFERENCES are mathjs (vector arithmetic of the ground marks and of the world placement, the load resultants and the mean velocity), Ajv (the schemas of the ground projection of a rendition and of the in-place velocity
  of a clip) and a SHA-256 digest of the serialized state; the subject answers with the owned `evaluate`, `evaluateDrawing` and validators.

  @id-distributed-load
  @level-quick
  @mode-differential
  Scenario: A distributed load is converted to eight resultants
    Given 100 N/m over 0.4 m of the torso
    When the pose is evaluated
    Then eight forces act at the sub-segment midpoints and sum to 40 N

  @id-unknown-ids
  @level-quick
  @mode-differential
  Scenario: Unknown ids are reported clearly
    Given an unknown pose id
    When the pose is evaluated
    Then an error names the asset and the poses it has

  @id-ground-follows-travel
  @level-quick
  @mode-differential
  Scenario: A ground projection follows horizontal travel without lifting or turning
    Given a planar ground contour bound to a moving bone
    When a walking clip is evaluated at the fixture times
    Then its rest contour follows the bone horizontal displacement in each view

  @id-catalog-ground-datum
  @level-quick
  @mode-differential
  Scenario: Catalog watercolor contact washes are authored at the floor
    Given the fixture animals, jumping child and traveling bus in Aquarell
    When their authored washes are drawn through their clips at each scale
    Then the upper edge stays near the floor at the same height through every frame
    And traveling figures carry their washes horizontally

  @id-world-placement
  @level-quick
  @mode-differential
  Scenario: Standalone placement restores travel to an in-place clip
    Given a clip drawn in the actor frame with an authored forward and lateral speed
    When its actor and world evaluations are compared through several rounds
    Then bones, anchors and centre of mass translate with its absolute world travel
    And the ground line in each elevation remains on the plane of travel
    And a one-shot clip holds its endpoint outside its playable interval

  @id-style-ground-projection
  @level-quick
  @mode-differential
  Scenario: A style rendition validates its ground projection in both languages
    Given a rendition whose first elevation shape opts into ground projection
    When the rendition is checked by the schema and the style validator, then the flag is set to text
    Then the schema accepts the boolean, the geometry issue has an English and a German message, and the schema and the validator reject the text

  @id-deterministic
  @level-quick
  @mode-differential
  Scenario: Evaluating twice gives bit-identical state
    Given a pose, a clip time and a transition time
    When each is evaluated twice
    Then the serialized states are the same

  @id-ring-flattening
  @level-quick
  @mode-differential
  Scenario: Capsules and ellipses are flattened finely and keep their authored order
    Given the standing pose at 1:100
    When it is evaluated
    Then capsules have at least 24 and ellipses at least 32 points, the shapes keep the authored order and closedness, and the plan has its authored shapes

  @id-bounds-on-ground
  @level-quick
  @mode-differential
  Scenario: The pose stands on the ground and its bounds match the nominal height
    Given the bounds pose at 1:100
    When it is evaluated
    Then the lowest point lies at the ground, the height matches the nominal one, the frame is 0 and the centre-of-mass velocity is zero

  @id-load-scale
  @level-quick
  @mode-differential
  Scenario: A load track scales its load
    Given the bag swing clip at one second
    When it is evaluated
    Then the shoulder bag force has the scaled magnitude and acts at the bag strap anchor

  @id-mean-velocity
  @level-quick
  @mode-differential
  Scenario: A planted loop averages its centre-of-mass velocity to the advance per second
    Given 240 samples of the walk clip over one period
    When their centre-of-mass velocities are averaged
    Then the mean equals advanceM / duration within the tolerance
