Feature: The asset export panel offers accessible quick defaults for its formats

  Scenario: Quick PDF uses the viewer while detailed PDF keeps its sheet selection
    Given a reader selected the seven-view PDF sheet on an asset detail page
    When they choose PDF in Quick export formats
    Then they download a one-page PDF of the current drawing
    And the seven-view detailed setting remains selected

  Scenario: An encoder probe does not block unrelated formats
    Given the asset offers PDF and DWG and the DWG availability check is pending
    When the reader opens Quick export formats
    Then PDF is immediately operable and DWG explains that its check is pending
    And the reader can return focus to the trigger with Escape

  Scenario: Format limitations are available from the menu
    Given the reader is viewing the 3D model
    When they open Quick export formats
    Then drawing formats explain their viewpoint requirement
    And applicable 3D formats can be downloaded with the current viewer settings
