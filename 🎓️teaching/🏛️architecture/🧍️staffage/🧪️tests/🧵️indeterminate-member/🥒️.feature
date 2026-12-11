@capability-staffage-indeterminate-member
@oracle-anastruct-staffage-indeterminate-member
@comparison-ordered-json-v1
Feature: Statically indeterminate members
  A member that is clamped and also propped, or that spans two fields, has reactions that statics alone cannot give; they follow from the compatibility of its deflections. The cases and the stored anastruct values live in 🧫️fixtures/🧵️indeterminate-member/🔣️.json.

  THE REFERENCE is the anastruct finite-element frame solver, which solves the same members again, and the closed forms: for a 4 m steel member under w = 2 kN/m clamped at one end and propped at the other the prop carries 3wL/8, the clamp 5wL/8 and wL²/8, and the largest deflection is wL⁴/185EI-type (0.0054 wL⁴/EI at 0.578 L from the clamp); for two fields of 3 m and 4 m on three supports the three-moment equation.

  @id-propped-reactions
  @level-quick
  @mode-differential
  Scenario: A propped cantilever carries 3wL/8 at the prop and wL²/8 at the clamp
    Given a 4 m member under a uniform load, clamped at one end and propped at the other, once as the root bone and once fixed to a parent bone that carries the clamp
    When the structure is solved quasi-statically
    Then the prop reaction is 3wL/8, the clamp reaction 5wL/8 and the clamp moment wL²/8, equal to anastruct within 1e-6 relative
    And the force and moment residual vanish

  @id-propped-deflection
  @level-quick
  @mode-differential
  Scenario: A propped cantilever deflects wL⁴/185EI at 0.578 L from the clamp and not at the supports
    Given the same two propped cantilevers
    When the deflection line is read
    Then the largest deflection equals the closed form and anastruct within 0.5 percent
    And the clamp and the prop do not deflect

  @id-unsupported-parent
  @level-quick
  @mode-differential
  Scenario: A member fixed to an unsupported parent is carried by its own supports
    Given a propped cantilever fixed to a parent bone that has no support, the clamp and the prop being the member's own supports
    When the structure is solved quasi-statically
    Then the parent is no clamp, the supports carry the whole load wL with the same reactions as the root propped cantilever, equal to anastruct within 1e-6 relative
    And the force and moment residual vanish

  @id-two-span-reactions
  @level-quick
  @mode-differential
  Scenario: A two-span member follows the three-moment equation
    Given a member of 3 m and 4 m on a pin and two rollers under a uniform load
    When the structure is solved quasi-statically
    Then the three reactions equal the three-moment solution and anastruct within 1e-6 relative
    And the force and moment residual vanish

  @id-two-span-deflection
  @level-quick
  @mode-differential
  Scenario: A two-span member deflects as anastruct says and not at the supports
    Given the same two-span member
    When the deflection line is read
    Then the deflection at every half metre equals anastruct within 0.5 percent of the largest deflection
    And the three supports do not deflect

  @id-frame-with-slings
  @level-quick
  @mode-differential
  Scenario: A rig with supports on bones below is solved as one frame
    Given a 4 m member on two frictionless contacts that carries two vertical arms, each with an inclined roller sling at its tip, under its weight and a lateral load on one arm
    When the structure is solved quasi-statically
    Then the contact and sling reactions equal anastruct within 1e-6 relative and the slings act along their normals
    And the force and moment residual vanish

  @id-released-bearing
  @level-quick
  @mode-differential
  Scenario: A bearing plate that would pull is released
    Given a 4 m member on two bearing plates that carries a vertical arm with a sling at its tip, under a point load 1 m from one plate that would pull the far plate 292 N
    When the structure is solved quasi-statically
    Then the far plate carries nothing, the near plate and the sling carry half the load each, equal to the hand statics and anastruct within 1e-6 relative
    And no support pulls and the force and moment residual vanish
