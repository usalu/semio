@capability-staffage-animation
@oracle-numpy-staffage-continuous-rotation
@comparison-ordered-json-v1
Feature: Looping clips can spin
  A looping clip may end with a closing key at t = durationS, which is the end of the last segment. The validator requires the closing key to equal the first key,
  except that a revolute joint without limits may differ by whole turns of 360 degrees. Sampling wraps t into [0, duration) and adds the difference of the closing
  key to the first key once per completed cycle, so the evaluated angle at t + duration differs by exactly that difference (720 degrees for two turns). Smooth
  tangents at the seam use the wrapped neighbour with the same offset, so angular velocity and the central differences of the kinematics are continuous. A looping
  clip without a closing key still wraps from its last key back to its first.

  @id-two-turns-per-loop
  @level-quick
  @mode-differential
  Scenario: A wheel spins two turns per loop
    Given a wheel whose closing key is the first key plus 720 degrees
    When it is evaluated at t and at t + duration
    Then the wheel angle differs by exactly 720 degrees
    And the angular velocity is the same on both sides of the seam
    And the wheel turns at a constant angular velocity through keys and seam
    And the centre of mass keeps its speed and centripetal acceleration across the seam
    And sampling adds the cycle difference to the offset once per completed cycle

  @id-limited-joint-closing
  @level-quick
  @mode-differential
  Scenario: A limited joint cannot spin
    Given a wheel joint with limits and a closing key 720 degrees away
    When the asset is validated
    Then a loop-closing issue is reported
    And a closing key a fraction of a turn away is reported as well
    And a closing key one whole turn back is accepted

  @id-unsupported-instant
  @level-quick
  @mode-differential
  Scenario: Instants without contact need a ballistic phase
    Given an asset without structure supports and a clip with a gap between contact spans
    When the asset is validated
    Then an unsupported-instant issue is reported unless a ballistic phase covers the gap

  @id-continuous-shaft
  @level-quick
  @mode-differential
  Scenario: A shaft turns continuously about its longitudinal axis
    Given a revolute shaft declared to have continuous twist and a clip that ends two complete turns ahead
    Then its evaluated rotation is continuous across both loop boundaries
    And a radially mounted point follows its shaft without axial displacement
    And a partial closing turn or an ordinary bounded joint fails the closing-key check

  @id-no-closing-key
  @level-quick
  @mode-differential
  Scenario: A loop without a closing key wraps back to its first key
    Given the spinning clip with its closing key removed
    When the asset is validated and evaluated around the seam
    Then there is no issue, the angle is continuous at the seam and equals the first key at t = 0 and the second key at t = 1 and t = 3
