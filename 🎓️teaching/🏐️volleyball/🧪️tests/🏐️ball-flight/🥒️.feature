Feature: Deterministic volleyball ball flight
  A language-agnostic specification; the seeded launches and the scipy oracle live in 🧫️fixtures/🏐️ball-flight/🔣️.json.

  Scenario Outline: Flight of a <kind> equals the scipy solution
    Given a FIVB ball from the catalog, a launch position, velocity, spin, wind and a seeded wake
    When the flight is integrated with fixed-step RK4 at 2 ms
    Then position, velocity and spin at 14 sample times equal scipy.integrate.solve_ivp (DOP853, rtol 1e-10) within 1 micrometre (velocity and spin within 1e-4)

    Examples:
      | kind          |
      | float-serve   |
      | topspin-serve |
      | jump-serve    |
      | high-set      |
      | spike         |
      | sky-ball      |
      | beach-wind    |

  Scenario: Without air the flight is the closed-form parabola
    Given an air density of zero
    Then the position equals p0 + v t + g t² / 2 within 1e-9 m

  Scenario: Drag only removes energy
    Then ½ (m + ρV/2) v² + (m − ρV) g z never increases along a flight with spin and wake

  Scenario: Spin bends the flight
    Then topspin lands short of a spinless ball and backspin lands beyond it
    And the Magnus acceleration points along ω × v

  Scenario: The drag crisis
    Then Cd is 0.47 below Re 2.5e5, 0.2 above Re 3.5e5 and never rises in between

  Scenario: Float is seeded
    Then the same seed repeats the flight bit for bit and different seeds drift apart by centimetres to decimetres over 9 m

  Scenario: Impact on floor and sand
    Then a vertical drop rebounds with the restitution speed, a sliding ball is brought to rolling, and sand rebounds less and sinks

  Scenario: Net crossing
    Then a crossing is reported as over, net, antenna or outside with its clearance

  Scenario: Inverse problem
    Given a start, a target, a spin and a flight time or an apex height
    When the launch velocity is solved on the full model
    Then the simulated ball passes the target within 1 cm

  Scenario: Cancellation
    Then an aborted batch rejects with the abort reason
