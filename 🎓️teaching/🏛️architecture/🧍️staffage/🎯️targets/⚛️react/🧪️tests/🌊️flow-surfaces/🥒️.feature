Feature: The thermodynamic flow on the comparison and the playgrounds
  Every surface that shows thermal figures shows their air flow with the controls of the viewer, in English and German, by pointer, keyboard and screen reader.

  Scenario: A placed figure carries its flow where it stands
    Given the placings and world points of the fixture "placed-flow"
    When a world point is projected on the stage of the section or of the floor plan
    Then it lands on the pixel numpy computes, shifted back by the root travel, mirrored and turned by the yaw

  Scenario: A part of the 3D scene carries its flow where it stands
    Given the standings of the fixture "placed-flow"
    When a point of the asset is placed in the scene
    Then it equals the point scipy rotates and moves

  Scenario: The air of a pane is one token of the address
    Given the airs of the fixture "placed-flow"
    When an air is written as a token and read again
    Then the token equals the one of the oracle and the air is identical
    And the default air is no token

  Scenario: Every pane of the comparison has its own air controls
    Given a comparison of two thermal panes, the second with wind 3 m/s towards 90°
    Then each pane offers the layers, the reference environment, temperatures, humidity, the wind dial, turbulence and mark detail
    And the flows of the two panes carry two different winds
    When the humidity or the wind of the first pane changes
    Then only the token of the first pane changes and only its flow is solved again

  Scenario: The playgrounds show the flow of every placement
    Given a section or a floor plan of two placements in the thermal view
    Then each placement has a flow layer and one set of controls changes the air of all of them
    And the flow disappears in any other view and the controls are in the reader's language
