@capability-staffage-inertial
@oracle-numpy-staffage-inertial
@comparison-ordered-json-v1
Feature: Inertial consistency of a moving body
  For a moving body the reactions sum to Σ m (g + a) (d'Alembert), friction is capped at μ·N, flight carries no reaction and the quasi-static twin ignores the accelerations.

  THE REFERENCE is numpy: it builds the two-contact moment equilibrium of the body from the fixture model with its own linear algebra (`🧫️fixtures/🏃️inertial-consistency/🔣️.json` is written by `🐍️.py`),
  caps the friction at μ·N and answers every statement below. The subject answers the same statements with the owned solver and the stored oracle values, with the tolerances of the original checks.

  @id-moving-balance
  @level-quick
  @mode-differential
  Scenario: Reactions balance weight plus d'Alembert forces
    Given a body with segment masses and segment accelerations on two ground contacts
    When the structure is solved with dynamics "inertial"
    Then the sum of reactions equals Σ m·(g + a) in both axes and the residual is zero

  @id-moving-reactions
  @level-quick
  @mode-differential
  Scenario: The foot reactions equal the numpy solution
    Given the moving body on two feet
    When the foot reactions are read
    Then the normal and the tangential reaction of each foot equal the numpy solution

  @id-inertial-forces
  @level-quick
  @mode-differential
  Scenario: The d'Alembert forces are listed and the inertial model is stated
    Given the moving body
    When the inertial forces and the notes are read
    Then at least sixteen forces -m·a are listed, they sum to -Σ m·a_x horizontally and the notes state the inertial model

  @id-friction-saturation
  @level-quick
  @mode-differential
  Scenario: Friction saturates
    Given horizontal accelerations that need more friction than μ·N
    When the structure is solved
    Then each tangential reaction is capped at μ·N, equals the numpy solution, the horizontal residual equals the unmet force and the notes say so

  @id-flight-balance
  @level-quick
  @mode-differential
  Scenario: Flight carries no reaction
    Given all segments accelerating with -g and no contact
    When the structure is solved
    Then there is no reaction and the force and moment residuals are zero

  @id-flight-note
  @level-quick
  @mode-differential
  Scenario: The airborne flight phase is stated as ballistic, not as unbalanced
    Given the flight phase
    When the notes are read
    Then they state "Airborne (no supports)" in English and "Flugphase (keine Auflager)" in German
    And they do not state "Unbalanced"

  @id-pulled-down
  @level-quick
  @mode-differential
  Scenario: The contact closest to the centre-of-mass projection is kept when every contact would pull
    Given accelerations that make every contact pull
    When the structure is solved
    Then exactly one contact stays active, the one closest to the centre-of-mass projection of numpy, and the notes say so

  @id-quasi-static-twin
  @level-quick
  @mode-differential
  Scenario: Accelerations are ignored when quasi-static
    Given the same accelerations with dynamics "quasi-static"
    When the structure is solved
    Then there are no inertial forces, the reactions equal the weight vertically and vanish horizontally and the notes state quasi-static

  @id-clip-sampling
  @level-quick
  @mode-differential
  Scenario: A force the supports cannot hold near a key is found between evenly spaced times
    Given a standing figure whose arm is keyed with linear easing, so its velocity steps at two keys that are none of 9 or 17 evenly spaced times
    When the force balance of the clip is checked at 9, 17 and 33 evenly spaced times and at the balance instants (the 9 times, every key, contact, phase and event time and the midpoints between them)
    Then 9 and 17 times find nothing, 33 times and the balance instants find exactly the two keys numpy finds from the same keys, and the catalog check with 9 samples reports them
