Feature: Detail drawings follow the latest selection without blocking the controls
  Scenario: A superseded or cancelled request never replaces the visible drawing
    Given the viewer has a completed drawing
    When the next request is replaced by another selection
    Then the obsolete work is cancelled
    And its late drawing cannot replace the completed drawing
    When the reader cancels the new selection and retries
    Then the retry draws the latest selection

  Scenario: Playback coalesces frames when drawing takes longer than a clock tick
    Given a clip frame is still being drawn
    When the paused clock moves twice before that drawing completes
    Then only the newest time is requested next
    And the drawing for the intermediate time is never shown
