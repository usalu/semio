Feature: Inspect live fleet topology in an interactive layout
  Scenario: Inspect connected machines and outlets
    Given a console reports three machines, two mesh probes and a device with two outlets
    And one outlet has a declared machine and the other an inferred machine
    When I open the Force layout
    Then the graph shows three machines, one power device and two outlets
    And the legend describes declared power, inferred power, successful mesh and failed mesh links
    When I hover over a machine
    Then the inspector shows its hardware, resource usage and connections
    When I focus the machine and press Enter
    Then it becomes the selected node

  Scenario: Adjust and recover the layout
    Given a machine in the Force layout has focus
    When I move it with an arrow key or drag it to another position
    And the console refreshes its current fleet data
    Then its position and selection are preserved
    When I zoom in and reset the layout
    Then all nodes return to the fitted layout

  Scenario: Switch to a mobile display in German
    Given the Force layout is visible
    When I choose German and view the console on a narrow display
    Then the legend and controls use German
    And the graph and inspector fit within the page width
