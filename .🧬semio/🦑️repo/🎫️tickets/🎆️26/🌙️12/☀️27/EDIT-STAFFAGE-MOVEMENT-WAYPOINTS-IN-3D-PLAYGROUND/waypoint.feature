Feature: Edit shared route waypoints in the 3D playground
  Scenario: Select and move a waypoint without orbiting the camera
    Given a selected actor has an editable waypoint on the ground
    When the reader drags its projected 3D handle across the ground
    Then the waypoint changes once to the corresponding bounded world position
    And the camera stays fixed during the drag
    And the same path appears in the plan playground

  Scenario: Cancel a 3D waypoint gesture
    Given a waypoint drag is in progress
    When the pointer is cancelled or a camera gesture takes over
    Then the preview is discarded and the stored waypoint is unchanged

  Scenario: Operate a waypoint from the keyboard
    Given a 3D waypoint handle has focus
    When the reader uses an arrow key
    Then the shared waypoint moves by the documented step
    When the reader opens its context menu and removes it
    Then focus moves to a remaining handle or the 3D canvas

  Scenario: Ground intersection is unavailable
    Given the camera ray is parallel to or points away from the ground
    When the reader tries to drag a waypoint
    Then no arbitrary world position is committed
    And the reader can use keyboard controls or change the camera

  Scenario: Camera and route remain usable on touch
    Given 3D waypoint handles have accessible 44 pixel targets
    When the reader pans or pinches away from a handle
    Then the camera changes and the shared route is not modified
