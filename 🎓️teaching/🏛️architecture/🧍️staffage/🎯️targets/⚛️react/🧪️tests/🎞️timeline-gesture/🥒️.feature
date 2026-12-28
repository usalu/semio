Feature: Timeline pointer gesture integrity
  Scenario: Open a placement menu without adjusting a track
    Given a placement has a timeline track from second two through second six
    When the reader opens the track actions from the keyboard, right click or its visible actions button
    Then the reader can seek to either endpoint, duplicate or remove the placement
    And Escape restores focus to the control that opened the menu
    And opening the menu does not change the track
  Scenario: An authored drive reaches a phase later than the constant speed estimate
    Given a vehicle starts at rest and has a twelve metre route at five metres per second
    And its second clip starts after a quarter of the route
    When the timeline shows its second clip marker
    Then the marker is placed at the authored time when the vehicle reaches three metres
    And the editable phase percentage is still twenty-five percent of the route
  Scenario: Cancel or lose a window drag
    Given a timeline window is being moved or resized
    When the owning pointer is cancelled or loses capture
    Then its preview is discarded and no placement edit is committed
  Scenario: Only the owning pointer controls a drag
    Given one pointer is dragging a timeline window or a phase boundary
    When another pointer moves, cancels, releases or tries to begin a drag
    Then the original preview and ownership remain unchanged
    And only release of the original pointer commits one edit
  Scenario: Phase boundary cancellation and keyboard editing
    Given a route phase boundary
    When its pointer is cancelled or loses capture
    Then its preview is discarded without changing its phase
    And keyboard edits remain available
