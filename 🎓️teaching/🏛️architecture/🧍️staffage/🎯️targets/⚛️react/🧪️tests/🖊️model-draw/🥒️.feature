Feature: Draw a movement path directly in 3D
  Scenario: Add points to the selected placement
    Given a placement is selected in the 3D playground
    When the reader opens placement actions and selects Draw path
    And clicks two valid ground locations
    Then the same shared path contains the two corresponding bounded world points
    And the points appear when the reader switches to Plan

  Scenario: Use a keyboard to draw and finish
    Given Draw path mode is active
    When the reader moves the ground cursor with arrow keys and presses Enter
    Then one waypoint is added using the same placement defaults as Plan
    When the reader presses Escape
    Then drawing ends and focus returns to its initiating control

  Scenario: Cancel an ambiguous or invalid gesture
    Given Draw path mode is active
    When a pointer is cancelled, dragged, joined by another touch, or its ray misses the ground
    Then no waypoint is added for that gesture
    And the reader receives appropriate feedback if the ground is unavailable

  Scenario: Camera gestures outside draw mode remain available
    Given Draw path mode is not active
    When the reader orbits, pans or pinches the 3D canvas
    Then the camera changes and no waypoint is added

  Scenario: Repeated points are not added
    Given the keyboard cursor is on the actor anchor or its most recent waypoint
    When Enter is pressed repeatedly without moving the cursor
    Then no zero-length adjacent waypoint is added
