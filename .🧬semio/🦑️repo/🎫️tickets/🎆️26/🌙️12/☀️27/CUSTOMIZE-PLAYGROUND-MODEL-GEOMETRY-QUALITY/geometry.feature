Feature: Playground model export geometry quality
  Scenario Outline: Detailed export refines adaptive geometry
    Given a playground composition with adaptive geometry and extruded geometry
    And both placements have authored transforms and animation
    When I export the composition as <format> with authored geometry
    And I export the composition as <format> with fine geometry
    Then the fine export has more triangles in the adaptive geometry
    And both exports have the same triangles in the extruded geometry
    And both exports preserve the placement transforms and animation

    Examples:
      | format |
      | GLB    |
      | FBX    |

  Scenario: Quick export preserves authored geometry
    Given fine geometry is selected for detailed GLB export
    When I use quick export
    Then the exported model uses authored geometry

  Scenario: Cancel fine geometry preparation
    Given a fine geometry export is preparing
    When I cancel the export
    Then preparation stops and no file is downloaded

  Scenario: JSON has no geometry preset
    When I choose JSON in detailed model export
    Then no geometry quality selector is shown
