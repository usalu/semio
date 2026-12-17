Feature: Export from the page header
  Scenario: Choose a format while inspecting an asset
    Given a loaded asset
    When I activate Export in the header
    Then the format controls appear above the viewer
    And activating Export again hides the controls

  Scenario: Export a placed drawing
    Given a playground with a loaded house
    Then the header offers SVG export in section and plan
    And SVG export is disabled in 3D
