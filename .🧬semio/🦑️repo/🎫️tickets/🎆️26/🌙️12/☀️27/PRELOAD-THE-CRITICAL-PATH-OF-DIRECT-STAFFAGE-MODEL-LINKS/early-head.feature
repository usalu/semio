Feature: Discover a direct model head before the application starts
  Scenario: Open a supported direct model link
    Given the release ships an immutable head index for the asset's category
    When the browser opens the asset in its 3D view
    Then it can preload that asset's head before mounting the viewer
    And it does not preload another category, asset or volume scale

  Scenario: Open a different surface or a constrained connection
    Given the release supports early model preloads
    When the reader opens a drawing, overview or recovery page, or has Data Saver enabled
    Then the document requests no model-head index or preload
