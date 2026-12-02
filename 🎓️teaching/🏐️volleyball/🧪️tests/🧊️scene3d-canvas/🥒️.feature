Feature: The canvas layer of the 3D scene
  A language-agnostic specification of sizing, loop, camera input and accessibility on a canvas.

  Scenario: Backend and size
    When WebGL2 is unavailable
    Then the software rasteriser is used and reported
    And demanding WebGL2 raises an error
    And the backing store is the CSS size times the device pixel ratio capped at 2 (halved for the software backend)

  Scenario: Loop
    When the page is hidden or the canvas is off screen
    Then no animation frame is requested until it is visible again

  Scenario: Reduced motion
    When the rig changes with reduced motion
    Then the camera jumps to its goal, otherwise it flies

  Scenario: Input
    Given the free orbit rig
    Then a pointer drag turns the orbit, two fingers pinch to zoom and pan, the wheel zooms
    And arrow keys turn, plus and minus zoom, double click resets
    And other rigs ignore the input
    And the canvas is focusable and takes no browser touch gestures
