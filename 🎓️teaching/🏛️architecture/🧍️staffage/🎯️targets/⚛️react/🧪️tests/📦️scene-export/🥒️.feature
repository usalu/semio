Feature: Export an animated playground scene
  Scenario: Export a composed route to supported model formats
    Given a playground with a moving actor and a selected material variant
    When the scene is exported as GLB, FBX and neutral JSON
    Then the files contain the composed animation
    And independent 3D readers can open the GLB and FBX
    And cancelling an export stops the worker
  Scenario: Export a still model at the playhead
    Given a figure travelling two metres in two seconds
    When the model is exported as a still GLB at one second
    Then an independent GLB reader finds the figure halfway along its route
    And the file contains no animation
  Scenario: Export a posed, skinned scene as a still FBX
    Given a moving parent and an animated joint with a skinned mesh
    When the model is exported as FBX at one second
    Then independent GLB and FBX readers show the same posed vertex positions
    And the FBX has no animation and uses the selected material at that instant
  Scenario: Export an animation interval at a chosen sampling rate
    Given a figure travelling two metres in two seconds
    When the interval from 0.25 to 1.75 seconds is exported at four frames per second
    Then independent GLB and FBX readers find an animation lasting 1.5 seconds
    And its first and last positions are 0.25 and 1.75 metres
    And step changes, rotation interpolation and events inside the interval are retained
  Scenario: Sample a key near a frame boundary in GLB
    Given an authored animation key and a sampled frame that round to the same glTF float timestamp
    When the interval is exported as GLB
    Then each encoded animation input is strictly increasing
    And an independent reader finds the correct clip extent and positions
