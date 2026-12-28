Feature: Movement route in the 3D playground
  Scenario: Project the selected actor's route
    Given a selected actor with a curved movement path
    When the 3D scene is displayed or its camera or viewport changes
    Then the same sampled route used for movement is projected onto the view
    And the route does not intercept pointer picking or alter exported scene geometry
    And deselecting the actor removes the preview
  Scenario: Points behind the camera
    Given some samples lie behind the viewer
    When the route is projected
    Then hidden segments do not join visible sections across the camera
