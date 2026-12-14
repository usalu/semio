@capability-staffage-cantilever
@oracle-anastruct-staffage-cantilever
@comparison-ordered-json-v1
Feature: Cantilever structural solution
  A 2 m steel beam is clamped at x = 0 with a fixed support, self-weight off, and carries a 1000 N downward point load at the tip. Every implementation must reproduce
  the anastruct oracle (`🧫️fixtures/🏗️cantilever/🔣️.json` is written by `🐍️.py`) and the closed form P·L³ / (3·E·I).

  THE REFERENCE is anastruct, a finite-element frame solver that shares no code with the owned solver. The oracle solves the beam again and answers every statement below with
  a verdict; the subject answers the same statements with the owned solver and the stored oracle values, with the tolerances of the original checks.

  @id-wall-reaction
  @level-quick
  @mode-differential
  Scenario: The wall reacts R_y = +P and M = +PL counter-clockwise with no horizontal force
    Given a 2 m steel beam clamped at x = 0 with a fixed support, self-weight off
    And a 1000 N downward point load at the tip
    When the structure is solved quasi-statically
    Then the wall reaction is +1000 N vertical and +2000 N·m counter-clockwise, with no horizontal force, and equals the anastruct reaction

  @id-equilibrium
  @level-quick
  @mode-differential
  Scenario: The residual force and moment are below 1e-9 relative
    Given the solved cantilever
    When the residual force and moment are read
    Then both are below 1e-9 relative to the load and to the wall moment

  @id-diagram-stations
  @level-quick
  @mode-differential
  Scenario: The moment is hogging and the shear constant
    Given the solved cantilever with at least 24 diagram stations
    When the bending moment and the shear are read along the beam
    Then the bending moment is -1000 · (2 - x) N·m, the shear is constant +1000 N between wall and tip, the axial force vanishes and the root values equal anastruct

  @id-extreme-fibre-stress
  @level-quick
  @mode-differential
  Scenario: The extreme-fibre stress is plus or minus M·c / I
    Given the root station of the beam
    When the extreme-fibre stresses are read
    Then they are plus and minus M·c / I of the anastruct root moment

  @id-tip-deflection
  @level-quick
  @mode-differential
  Scenario: The tip deflects P·L³ / (3·E·I) downward
    Given the deflection line of the beam
    When the tip is read
    Then it lies at x = 2 m, deflects downward within 0.5 % of anastruct and within 0.01 % of the closed form, and the wall does not deflect

  @id-quasi-static-label
  @level-quick
  @mode-differential
  Scenario: The model is labelled quasi-static in both languages
    Given the solved cantilever
    When the notes and the dynamics are read
    Then the notes state "quasi-static" in English and German, the dynamics are quasi-static and there are no inertial forces
