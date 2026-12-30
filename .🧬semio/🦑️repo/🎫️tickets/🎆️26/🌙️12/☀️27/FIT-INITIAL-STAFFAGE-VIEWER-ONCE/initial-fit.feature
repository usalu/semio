Feature: Fit a model once after its initial look is configured
  Scenario Outline: First frame matches ordinary configuration
    Given a model with multiple scenes, a pose and an animated clip
    When the initial <selection>, scene and preset are applied atomically
    Then one camera fit occurs before ready
    And the camera and visible geometry equal ordinary sequential configuration
    And subsequent camera and selection changes remain interactive
    Examples:
      | selection |
      | pose      |
      | animation |

  Scenario: Preparation is cancelled before a document is ready
    When the pending preparation is cancelled
    Then no initial configuration or ready event is delivered
