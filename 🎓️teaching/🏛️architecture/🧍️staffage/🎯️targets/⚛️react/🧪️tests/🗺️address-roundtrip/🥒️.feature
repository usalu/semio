Feature: Shareable addresses
  Every meaningful state of the archive is in its address, so a link reproduces it.

  Scenario: A route survives a round trip
    Given the address "#/humans/walking-commuter"
    When it is parsed and formatted again
    Then the address is unchanged

  Scenario: A viewer state survives a round trip
    Given a viewer showing the thermal view at 1:50 on the clip "walk" at 1.25 s, zoomed 2.5 times and panned
    When its parameters are written and read again
    Then every setting, including the environment overrides, is equal

  Scenario: The air survives a round trip
    Given a viewer with a reference environment preset, every environment value set by hand, a logarithmic wind profile, turbulence, parcel life, seed and the detail of the flow marks
    When its parameters are written and read again
    Then every setting is equal and the parameters stand in one stable order
    And a value equal to its default is dropped, a bearing is folded into 0 to 360 degrees and every value is held in its range

  Scenario: Defaults write nothing
    Given the default viewer
    Then its address query is empty

  Scenario: Unreadable values fall back
    Given the query "view=bogus&scale=-3&zoom=nope"
    Then the viewer uses the default view, scale 100 and fitted zoom

  Scenario: A comparison keeps four panes
    Given four panes with different assets, views and poses or clips
    When written and read again
    Then the four panes are equal

  Scenario: A playground layout keeps positions on the ground
    Given a layout whose bench lies beyond the ground length
    Then it is clamped to the end of the ground

  Scenario: Viewpoint keys in an asset address
    Given an asset address with a viewpoint
    When the viewpoint is parsed
    Then the three planar viewpoints and both spatial viewpoints are accepted
    And an unknown viewpoint falls back to the default

  Scenario: The flow duration default
    Given a thermal drawing with air flow and no specified parcel life
    When the drawing and screen defaults are read
    Then both use fourteen seconds of developed flow

  Scenario: Camera and air parameters share renderer defaults
    Given the default camera and the solver and drawing defaults in an asset address
    When the parameters are parsed and written again
    Then the resulting query is empty
    And an explicit plan camera, tracer and pathline layers and a custom tracer exposure round-trip

  Scenario: Sharing a precise multi-phase composition
    Given a cyclist scene with two waypoints less than one centimetre apart, precise travel speed, clip phases and a dwell
    When a reader opens the shared Playground address
    Then the scene retains both distinct waypoints and their exact coordinates
    And the travel speed, timeline, ground dimensions, phases and dwell retain their exact values

  Scenario: Sharing an intentionally empty composition
    Given an empty Playground with default scene settings
    When a reader opens its shared address
    Then the link offers an empty scene even if the reader already has a local composition
    And ordinary Playground navigation opens the current local scene
