@capability-staffage-house-outlook
@oracle-three-staffage-house-outlook
@comparison-ordered-json-v1
Feature: An eye-level view looks along the house's principal bearing

  @id-outlook-camera
  @level-quick
  @mode-differential
  Scenario: The native perspective framing matches an independent camera
    Given eye positions, principal view vectors, and vertical fields of view
    When the outlook camera is placed at those coordinates
    Then its eye, center ray, vertical framing rays, and near plane agree with a Three.js perspective camera

  @id-outlook-address
  @level-quick
  @mode-differential
  Scenario: A house's outlook can be shared and cleared
    Given a house link with its outlook selected
    When the link is read and a standard plan camera is selected
    Then the first address retains the outlook and the second retains only the plan camera

  @id-outlook-solar-frame
  @level-quick
  @mode-differential
  Scenario: The solar lighting uses the same scene axes as the house geometry
    Given the eight houses at a sunny summer hour
    When solar vectors enter the neutral renderer
    Then each light direction follows the same axis conversion as the posed model

  @id-outlook-sky
  @level-quick
  @mode-differential
  Scenario: The outlook background reflects solar elevation and cloud cover
    Given clear night, twilight, and daylight and cloudy daylight
    When their sky colors are resolved
    Then the colors agree with the reference palette interpolated by Three.js
