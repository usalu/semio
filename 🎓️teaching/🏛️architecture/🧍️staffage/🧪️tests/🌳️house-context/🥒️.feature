@capability-staffage-house-context
@oracle-three-staffage-house-context
@comparison-ordered-json-v1
Feature: European house gardens and solar arrays share the same 2D and 3D geometry

  @id-context-projections
  @level-quick
  @mode-differential
  Scenario: Every house carries seasonal planting and the correct site-specific photovoltaic layouts
    Given the eight authored houses and their seasonal garden and panel schedules
    When the site plans are generated for winter, spring, summer and autumn
    Then each photovoltaic plan footprint agrees with the projection of its three-dimensional panel face
    And the three supported Lavaux sail faces point south within twelve degrees and receive direct spring and summer noon sun

  @id-parcel-finish
  @level-quick
  @mode-differential
  Scenario: Weather covers the upper surfaces of each parcel without bleaching its sides or plants
    Given the eight houses in the same growing season with clear, damp and snowy finishes
    When the site plan and body are generated at one to five hundred
    Then rain darkens each planting bed and edging in both views
    And the snow footprint matches each bed and edging while their sides and plant colours stay intact
    And each snow layer follows only the upward faces of its supporting solid
    And all three rooftop playing surfaces and the outdoor swing pad collect snow while nets keep their colour
    And only the two exposed apron strips and side path receive snow on the Lavaux driveway
    And the three front lawns stop collecting snow at the same projecting roof edge
    And the seven partially sheltered parcels keep snow off the paving beneath their soffits
    And at every authored scale each snow shell is connected and all garden and furniture solids have unique identifiers

  @id-site-solar-exposure
  @level-quick
  @mode-differential
  Scenario: The seasonal sun reaches the sculptural and roof photovoltaic fields
    Given the seven posed site sculptures and the three re-spaced roof arrays
    When the sculpture faces are checked at March noon, March mid-afternoon, June noon and December noon
    And the three roof arrays are checked at March noon and mid-afternoon and June morning, noon and mid-afternoon
    Then every panel has useful front incidence and the tested interior rays are clear of the parcel structures
    And at most two tested winter rays at Amager may meet the retained rowan branches
    And the modeled sun direction agrees with the independent SunCalc direction

  @id-parcel-snow-depth
  @level-quick
  @mode-differential
  Scenario: Lying snow uses the selected depth on the Lavaux court
    Given the same winter day with zero, 5 cm and 24 cm of lying snow
    When the 3D court and site plan are generated
    Then the layer above the court measures the chosen vertical depth and disappears at zero
    And the two snowy plans agree while the model cache distinguishes their depths

  @id-stepped-roof-sun
  @level-quick
  @mode-differential
  Scenario: Stepped racks limit mutual shading at Wachau and Roundstone
    Given the 24 Wachau and 16 Roundstone roof modules
    When sixteen rays per module follow the sun at seven local times in March, June and December
    Then all Wachau samples are clear
    And Roundstone has at most 18 blocked rays at March 15:00 and 50 at December noon and none at the other times

  @id-snow-walk
  @level-quick
  @mode-differential
  Scenario: Winter visitors stand on compressed snow and shelter in deep snow
    Given the eight house parcels at midday in January
    When lying snow is 4, 12 or 25 centimetres deep
    Then each shoe sinks one quarter of the layer up to three centimetres into the local snow surface
    And at 26 centimetres and two metres the visitor is absent from both plan and body
