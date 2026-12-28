Feature: Camera gesture receipt zoom
  Scenario: A zoomable camera reports its live zoom
    Given a perspective or orthographic camera with live zoom 3
    When a camera gesture ends
    Then its receipt has zoom 3

  Scenario: A camera has no zoom
    Given a camera without a zoom and a supplied zoom of 7
    When a camera gesture ends
    Then its receipt has zoom 7
    And a missing supplied zoom falls back to 1
