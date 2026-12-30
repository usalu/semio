Feature: Load only the chosen Staffage rendition
  Scenario: Open a realistic or measured figure
    Given the asset lists alternate styles
    When I view the realistic or measured figure
    Then no alternate rendition is requested

  Scenario: Select a decorative style
    Given the same catalog lists more than one alternate style
    When I select Goofy for an applicable view
    Then exactly the Goofy rendition is read
    And the realistic figure remains visible while it is loading

  Scenario: Cancel or retry a rendition
    Given two views share a selected rendition request
    When one view cancels
    Then the other view still receives the rendition
    And a failed selected read can be retried explicitly
