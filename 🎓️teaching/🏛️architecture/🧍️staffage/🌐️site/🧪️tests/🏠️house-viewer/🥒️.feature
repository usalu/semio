@capability-staffage-house-viewer
@oracle-playwright-staffage-house-viewer
@comparison-ordered-json-v1
Feature: A house opens and remains interactive in the model viewer
  THE REFERENCE is Chromium driven by Playwright: the calendar changes the solar reading, and the camera and cloud cover reflected in the rendered controls must match the browser address after interaction and reload.

  @id-house-camera
  @level-long
  @mode-differential
  Scenario: Open a house model and change its camera
    Given the built site in an English desktop browser
    When the slope cantilever house opens at its front camera and the reader toggles the regional landscape, opens the cantilever-room outlook, selects a leap-day hour and 70 percent cloud cover, and switches to plan
    Then the garden has a captioned planting table with six species, modeled positions, site plan zone codes, and source links
    And the model stage in the planting table changes from spring bloom to summer dormancy
    And setting daily rainfall to twelve millimetres and then explicit zero switches the rendered ground from damp to dry
    And light rain and calm wind show rainwear and an umbrella in the ready house model
    And the midnight model reports no outdoor activity
    And restoring weather normals preserves the house, leap day, hour, and camera
    And the ready model loads the regional landscape and returns to the parcel
    And the eye-level outlook restores from its address and a standard camera returns to the parcel
    And the address and stage show the plan camera, cloud cover, date and hour after history navigation and reload
    And the Repeated hour control selects the second autumn occurrence and keeps it after reload
