Feature: 3D playground JSON export names
  Scenario: Detailed JSON after choosing an FBX or GLB representation
    Given the detailed model export has a selected representation
    When the format is changed to JSON and a timeline range is exported
    Then the filename names the scale and range without a representation
    And the full model document is exported without a scene or variant filter
  Scenario: Quick JSON export
    Given a representation was chosen in detailed export settings
    When JSON is exported through the quick formats menu
    Then its filename names the scale without a representation or range
    And the full model document is exported without a scene or variant filter
