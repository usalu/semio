Feature: The 3D model in the viewer and the address
  Scenario: The address
    When a link carries vp=model, vp=axonometric and cam=front
    Then they are read, written canonically with the defaults dropped and an unknown viewpoint or camera is reported in words
    And the comparison and the playground say they draw planar viewpoints only and compare in the side elevation
  Scenario: The viewpoint selector
    Then it is one radio group of the three viewpoints, the sheet, the axonometric view and the 3D model in English and German
    And an asset without a volume keeps both new choices with the reason
  Scenario: The viewer in 3D
    When the 3D model is chosen
    Then one patch changes the viewpoint, pose, time and scale stay, the stage and the shared transport are shown, the 2D zoom controls are not, and the camera is written back to the address
  Scenario: The browser claims a touch gesture on the 2D stage
    Given a touch drag has moved the drawing temporarily
    And the stage allows native vertical scrolling and pinch zoom
    When the browser cancels the pointer to scroll the page
    Then the temporary transform clears and no pan is saved
    And a subsequent completed drag saves its pan
  Scenario: Inspecting on a narrow screen
    When a model is opened on a phone or tablet
    Then the collapsed viewer controls sit immediately before the stage
    And opening the controls reveals the representation, viewpoint and scale selectors
  Scenario: Reading and operating a tall native select
    Given a camera or speed selector with a touch-sized target
    Then its selected value and arrow are vertically centered beside the label
    And a long choice can be reached by keyboard and read within the available width

  Scenario: A named floor plan uses the same pan and zoom controls as a figure
    Given the cellar plan of the slope cantilever house at print size
    When the reader zooms in
    Then the drawing grows by a quarter and the drawing scale stays the same
    And choosing a standard viewpoint leaves the named drawing
