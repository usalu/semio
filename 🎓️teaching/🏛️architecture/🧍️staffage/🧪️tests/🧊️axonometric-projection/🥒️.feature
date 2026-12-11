@capability-staffage-axonometric-projection
@oracle-three-staffage-axonometric
@comparison-ordered-json-v1
Feature: The axonometric camera is the fourth camera of the depiction
  The side elevation, the front elevation and the plan have one camera each; the axonometric view is the same
  family seen from an azimuth and an elevation, scaled so that the vertical axis is true to scale.

  THE REFERENCE is three's `OrthographicCamera` with `lookAt` (the neutral frame is three's frame: right-handed, +Y up). It is built from the azimuth and the elevation of the
  fixture only; the subject answers with the owned camera, the planar cameras and the viewer preset. Numbers are rounded to ten decimals on both sides.

  @id-camera-vectors
  @level-quick
  @mode-differential
  Scenario: The axes, the normalisation and the axis scales equal the camera of the reference
    Given the isometric, dimetric, free 30/20, side-elevation and front-elevation cameras of the vectors in 🧫️fixtures/🧊️axonometric-projection
    When their angles, axes, looking direction, normalisation and axis scales are read
    Then they equal the camera that three builds from the same angles

  @id-hand-points
  @level-quick
  @mode-differential
  Scenario: The hand-computed points project to the picture and the depth of the reference
    Given the hand-computed points of the vectors, each with its camera
    When each is projected
    Then x, y and the depth towards the viewer equal the reference

  @id-axis-scales
  @level-quick
  @mode-differential
  Scenario: The axes that are to scale are the ones the camera states
    Given the isometric camera, the ISO 5456-3 dimetric camera and four free cameras
    When one metre is projected along the ahead, up and left axes
    Then the isometric picture shows 1 : 1 : 1 and the dimetric picture 1 : 1 : 1/2, the vertical axis is always 1, the isometric ahead axis is at -30 degrees and a diagonal is not to scale

  @id-three-orthographic
  @level-quick
  @mode-differential
  Scenario: An independent implementation projects the same forty points
    Given three's OrthographicCamera looking at the origin from the eye of each camera in the neutral frame
    When forty scattered points are carried through its inverse world matrix
    Then x, y and the depth equal the axonometric projection after the normalisation

  @id-planar-cameras
  @level-quick
  @mode-differential
  Scenario: The planar cameras are the axonometric camera at azimuth 90 and 0 and elevation 0
    Given the side and front elevations
    When forty points are projected through each
    Then the pictures equal those of the reference camera, and the axonometric camera has the same picture, nearness and looking direction

  @id-viewer-preset
  @level-quick
  @mode-differential
  Scenario: The viewer's axonometric preset is the isometric camera
    Given the view matrix of the axonometric preset of the kernel viewer
    When forty points are carried through it and its yaw and pitch are read
    Then the yaw and pitch equal the isometric angles and the pictures equal the reference up to the normalisation

  @id-camera-refusals
  @level-quick
  @mode-differential
  Scenario: Angles outside the documented range are refused with bilingual camera refusals
    Given an azimuth above 180, an elevation below 0, above 75 and 99 degrees and a NaN azimuth
    When the camera is built
    Then each is refused with a camera- code and, where it carries a reason, an English and a German text
