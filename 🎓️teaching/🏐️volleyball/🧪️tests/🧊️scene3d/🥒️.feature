Feature: The 3D volleyball scene
  A language-agnostic specification of the scene composition on the framework renderer.

  Scenario: Overlay geometry
    Then every generated overlay solid (shadow blob, ring, cross, disc) winds counter-clockwise seen from outside
    And a ribbon writes a strip of the given width that ends in an arrowhead

  Scenario: Handcrafted props
    Given the staffage assets volleyball-court, beach-volleyball-court, volleyball-net-system, volleyball and beach-volleyball
    Then the court of the discipline is drawn with its playing surface at y = 0 and the net on the axis x = 0
    And the net top hangs at 2.43 m for men and at 2.24 m for women through the net-height joint
    And the indoor ball is drawn on an indoor court and the beach ball on the beach

  Scenario: One library, many frames
    Given a library of markers, ribbons, the court, net and ball assets, ribbons and the baked figures uploaded once
    When snapshots of both disciplines are drawn
    Then the backend is loaded once
    And draws are listed opaque, blended, then lines
    And only dynamic vertex ranges are updated

  Scenario: Teams and highlights
    Then home players wear blue and away players red-orange, skin and shoes keep their colour
    And selected and related players stand in rings

  Scenario: Ball and net
    When the ball has an angular velocity
    Then the ball asset keeps its centre on the ball and its orientation advances by that rotation
    When the ball crosses the net plane inside the mesh
    Then the net plays its ball-into-net clip for the clip's duration and relaxes to rest

  Scenario: Pictures
    When the scene is rendered headlessly
    Then the court, lines, free zone, both teams, the selected ring, the ball and the net appear where gl-matrix projects them
    And the same snapshot renders to identical pixels

  Scenario: Cost
    When twelve players are drawn
    Then the CPU time of a frame is below 2.7 ms
