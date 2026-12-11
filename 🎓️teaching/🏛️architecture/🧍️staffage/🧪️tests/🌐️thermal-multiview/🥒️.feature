@capability-staffage-thermal-multiview
@oracle-numpy-staffage-thermal-multiview
@comparison-ordered-json-v1
Feature: Thermal and transport read the same physical state in the side, front and top view
  The thermal field and the air transport (parcels, their pathlines and the flow field drawn as streams, tracers, moisture, fog and paths) are solved once per instant in world metres
  (x ahead, y up, z left, a left-handed frame) and only projected afterwards: elevation (x, y), front (z, y), plan (x, z) through the cameras of the views module.
  The wind is a horizontal bearing from +x towards +z, so a crosswind drifts parcels sideways in the plan and not at all in the side view.

  THE REFERENCE is numpy: the passive wind drift of a zero-momentum parcel, the orthographic projection of world points, the symmetric auto range and the weighted means, computed live by python. The owned side states the verdict of every check of the former vitest file (🔬️checks/🟦️.ts); where a claim is a number (the drift speed) both sides project it.

  @id-thermal-one-value
  @level-quick
  @mode-differential
  Scenario: One region has one value, one legend and one range in all three views
    Given the jogger on the run cycle and the diesel generator on the load cycle at the same time and environment
    When the thermal view is drawn in elevation, front and plan with the shared range and with the auto range
    Then every region carries the solved surface temperature wherever it is visible
    And the legends of the three views state the same quantity, unit, range, stops and conditions

  @id-regions-not-visible
  @level-quick
  @mode-differential
  Scenario: A region that a viewpoint cannot see is named in its legend
    Given a thermal view in which a viewpoint cannot see a region
    When its legend is read
    Then the region is named instead of being dropped silently

  @id-flow-same-place
  @level-quick
  @mode-differential
  Scenario: Vapour puffs, parcel paths and streams sit at the same world place in every view
    Given the breath of the jogger and the exhaust of the generator
    When the flow view is drawn in the three views
    Then each vapour cloud is at the projection of the world position of its puff and each drawn path is the projected history of its parcel
    And the three views draw the same paths, clouds, streams and legends

  @id-same-parcels
  @level-quick
  @mode-differential
  Scenario: The same world parcels are solved whichever view asks
    Given one world field
    When each view asks for its parcels
    Then they are the same

  @id-legends-identical
  @level-quick
  @mode-differential
  Scenario: The legends of the flow layers are identical in every view
    Given the flow layers
    When their legends are drawn in each view
    Then they are identical

  @id-no-arrow-on-axis
  @level-quick
  @mode-differential
  Scenario: A stream along the viewing axis gets no arrow head
    Given a stream that points along the viewing axis
    When it is drawn in the front view and in the side view
    Then the front view draws no arrow head there, while the side view draws it

  @id-crosswind-drift
  @level-quick
  @mode-differential
  Scenario: A crosswind drifts parcels sideways
    Given a wind bearing of 0, 30, 90 and 180 degrees on a transpiring tree without turbulence
    When the pathlines are read
    Then they follow the numpy drift U (cos bearing, sin bearing) t in x and z

  @id-moving-emitter
  @level-quick
  @mode-differential
  Scenario: A moving emitter and its older parcels stay consistent in world space
    Given a figure that moves sideways and turns its head
    When the field is solved
    Then the emitter moves linearly in z, its direction turns with the head and earlier parcels keep their world positions

  @id-nozzle-fan
  @level-quick
  @mode-differential
  Scenario: The breath of a nozzle fans in both transverse planes
    Given a nozzle
    When its breath is fanned
    Then both transverse planes have the same half angle

  @id-scrubbing-equals-playing
  @level-quick
  @mode-differential
  Scenario: Scrubbing equals playing
    Given a figure that moves and turns
    When it is played frame by frame, scrubbed in any order and evaluated cold
    Then the fields are bitwise identical

  @id-opposite-winds
  @level-quick
  @mode-differential
  Scenario: Opposite winds blend through calm
    Given two opposite winds
    When they are blended in thermal and in transport
    Then the blend passes through calm as a velocity vector

  @id-loop-boundary
  @level-quick
  @mode-differential
  Scenario: The thermal history is continuous across a clip loop boundary
    Given a looping clip
    When the thermal history is read across the boundary
    Then it is continuous

  @id-neutral-grey
  @level-quick
  @mode-differential
  Scenario: A fixed range states the clamped neutral grey
    Given a fixed range
    When its legend is read
    Then it states the clamped neutral grey and not the unclamped air temperature

  @id-legend-language
  @level-quick
  @mode-differential
  Scenario: The legends say in both languages what no hatch means
    Given the thermal and flow legends
    When they are read in English and German
    Then the absence of a hatch and the second reading of moist air are stated

  @id-merged-weights
  @level-quick
  @mode-differential
  Scenario: Merged regions are weighted by area times exposed fraction
    Given merged regions
    When their values are merged
    Then they are weighted by area times exposed fraction

  @id-emitter-frame
  @level-quick
  @mode-differential
  Scenario: Emitters sit at the 3D frame of a spread or twisted bone
    Given a spread or twisted bone
    When its emitter is placed
    Then it sits at the 3D frame consistently with the anchors

  @id-transient-bitwise
  @level-quick
  @mode-differential
  Scenario: Transient temperatures are bit-identical cold, played and scrubbed
    Given a thermal session
    When it is played in order, scrubbed in reverse and evaluated cold
    Then the temperatures are bit-identical

  @id-transient-grid
  @level-quick
  @mode-differential
  Scenario: One epoch has one grid and one start
    Given queries of one epoch at different times
    When their grid and start are planned
    Then they are the same

  @id-numpy-reference
  @level-quick
  @mode-differential
  Scenario: The drift, the projections and the auto range agree with numpy
    Given the drift of four bearings, the puffs of the jogger in three views and the thermal legend of the auto range
    When numpy recomputes them from the same input
    Then the observed values agree with numpy
