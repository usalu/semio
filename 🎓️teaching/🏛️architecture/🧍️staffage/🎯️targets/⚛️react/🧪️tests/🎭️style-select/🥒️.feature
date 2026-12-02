Feature: Styles are chosen in the viewer, shared in the address and found by filter
  Realistic is the explicit initial style of the viewer. Every other style is a handcrafted rendition that is offered only where it exists for the asset and covers the scale.

  Scenario: The style survives a round trip
    Given a viewer showing the style goofy and a comparison pane in the style manga
    When their parameters are written and read again
    Then the address carries st=goofy and the pane token ends with its style, and every setting is equal
    And realistic writes nothing and an unknown style is dropped and reported in words

  Scenario: The style filter survives a round trip and narrows the archive
    Given the filter sty=goofy,retro
    When it is parsed, written and applied to assets with different styles
    Then only assets that list every checked style remain

  Scenario: A style that cannot be offered says why
    Given an asset with a goofy rendition drawn at 1:50 (valid 1:20 to 1:75)
    When the scale is 1:100, the asset lacks the style, the view is measured or the file failed
    Then the style is disabled with a reason of its own, in English and in German
    And a measured view disables every style but realistic

  Scenario: The viewer disables styles with an accessible reason
    Given the viewer of an asset with a goofy rendition
    When the scale is inside its range, outside it, or the view is thermal
    Then goofy is chosen, disabled with the range, or disabled with the measured-view reason

  Scenario: The texts are complete
    Then every style has a name and every key of the style texts exists in English and German with the same placeholders
