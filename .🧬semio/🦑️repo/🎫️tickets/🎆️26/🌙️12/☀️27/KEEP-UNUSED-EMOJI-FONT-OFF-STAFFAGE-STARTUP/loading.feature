Feature: Browser emoji font coverage
  Scenario: Opening a Staffage model with text outside the emoji font coverage
    Given a cold browser opening a direct Staffage model link
    When the model renders localized labels and measurements
    Then characters missing from Noto Emoji do not request the complete emoji face
    And the model reaches its first frame

  Scenario: Rendering supported emoji after a direct model load
    Given the same browser with an unused Noto Emoji face
    When the page renders supported single and joined emoji in the shared font stack
    Then it requests the same complete regular font once
    And it renders the same emoji glyphs as the unrestricted face
