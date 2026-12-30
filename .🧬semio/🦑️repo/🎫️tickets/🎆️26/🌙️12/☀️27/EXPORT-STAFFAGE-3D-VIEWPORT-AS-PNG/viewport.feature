Feature: Export the active 3D viewport as PNG
  Scenario: Capture a ready individual model
    Given a ready 3D asset view at a chosen camera, pose and representation
    When the reader exports a 3D viewport PNG
    Then the decoded PNG contains the active renderer pixels at device resolution
    And changing the camera changes the captured image
    And the planar PNG workflow is unchanged

  Scenario: Capture a composed scene
    Given a ready 3D Playground with placed assets and a current playhead
    When the reader chooses PNG from the model export controls
    Then the decoded image shows the current camera and playhead
    And visible flow layers are composited above the model

  Scenario: Capture cannot proceed
    Given the renderer is not ready or its graphics context is lost
    When the reader requests a viewport PNG
    Then no blank image is downloaded and the failure is reported
    And cancelling an in-progress capture prevents its download
