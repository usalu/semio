Feature: Browser recordings hold the final scheduled picture
  Scenario Outline: An independent decoder observes the full recording interval
    Given <frames> pictures are exported at <fps> frames per second as <format>
    When the resulting file is opened in an independent browser decoder
    Then the decoded interval is within 150 milliseconds of <duration> seconds
    And the decoder reports the original frame dimensions

    Examples:
      | frames | fps | format | duration |
      | 1 | 2 | MP4 | 0.5 |
      | 2 | 2 | MP4 | 1.0 |
      | 8 | 4 | MP4 | 2.0 |
      | 2 | 2 | WebM | 1.0 |
