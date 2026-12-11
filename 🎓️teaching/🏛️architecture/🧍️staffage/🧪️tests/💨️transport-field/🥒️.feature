@capability-staffage-transport
@oracle-mathjs-staffage-transport
@comparison-ordered-json-v1
Feature: Transport field
  Air parcels live in world space on the absolute timeline; the field at a time is a pure function of that time.

  THE REFERENCE is mathjs: the oracle solves the same fields and measures every distance, mean, spread, extreme and equality with `math.distance`, `math.mean`, `math.std`, `math.max`, `math.min` and `math.deepEqual`; the subject measures them natively and states the contract bounds.

  @id-head-turn
  @level-quick
  @mode-differential
  Scenario: The head turns after parcels were emitted
    Given a head turning by 90 degrees between 3 s and 4 s
    When the field is solved before and after the turn
    Then the pathlines of earlier parcels are unchanged
    And only parcels born after the turn leave along the turned direction

  @id-walking-trail
  @level-quick
  @mode-differential
  Scenario: A walking source leaves a trail
    Given a figure walking at 1.3 m/s through several clip loops
    When the field is solved at 9 s
    Then parcels start at the world position of their birth instant on a straight line
    And the oldest parcel stays near its birth position

  @id-wind-change
  @level-quick
  @mode-differential
  Scenario: The wind changes in the timeline
    Given a wind that rises from 0 to 3 m/s at 6 s
    When the field is solved at 9 s
    Then the pathlines agree with the calm solution before 6 s and are pushed downwind afterwards

  @id-play-equals-scrub
  @level-quick
  @mode-differential
  Scenario: Play equals scrub
    Given a walking figure with a head turn
    When the field is played at 24, 25, 30 and 60 frames per second, scrubbed in reverse and evaluated cold
    Then every field at a common time is bit-identical

  @id-no-teleport
  @level-quick
  @mode-differential
  Scenario: Parcels never teleport
    When consecutive 1/120 s fields are compared
    Then no parcel moves more than 1.5 times its speed times the step

  @id-exhaust-level
  @level-quick
  @mode-differential
  Scenario: Exhaust follows its operating level
    Given an engine that ignites at 2 s to 3 s and shuts down at 8 s to 9 s
    Then no parcel is born before ignition or after shutdown and flow and temperature rise scale with the level

  @id-plume-heat
  @level-quick
  @mode-differential
  Scenario: Plume heat
    Given a body whose thermal solver reports 60 W sensible heat for its plume region
    Then the plume stream releases 60 W as buoyant air

  @id-transpiration
  @level-quick
  @mode-differential
  Scenario: Transpiration
    Given a crown with six transpiration anchors and 150 W latent heat
    Then parcels carry vapour only at ambient temperature, start at the six anchors and release 150 W divided by the latent heat of vaporisation

  @id-condensation
  @level-quick
  @mode-differential
  Scenario: Condensation
    Given exhaled air at 34 degrees and 95 percent humidity
    Then supersaturated parcels exist in 5 degree air and none in 30 degree air
    And the flow field carries exactly those parcels as its fog puffs

  @id-streams-not-paths
  @level-quick
  @mode-differential
  Scenario: Streams are not paths
    Given steady wind and no jets
    Then the streams of the flow field are straight lines at the wind speed, one arc-length step per point
    And after a wind change the path of a parcel is bent while streams of the instant exist
    And the flow field carries the path of every parcel only when pathlines are asked for

  @id-inhalation
  @level-quick
  @mode-differential
  Scenario: Inhalation draws streams into the nostril
    Given a breathing figure while it inhales
    Then six streams seeded around the nose end nearer to it than they began

  @id-seed-determinism
  @level-quick
  @mode-differential
  Scenario: The field is deterministic in the seed
    Given the same figure solved with seeds 7, 7 and 8
    Then the first two fields are bit-identical and the third differs

  @id-breath-pattern
  @level-quick
  @mode-differential
  Scenario: Breath is emitted only while exhaling, by the nose or the mouth pattern
    Given a resting and an active figure
    Then the resting figure breathes only through the nose, the active one only through the mouth, and every breath parcel is born while air flows

  @id-tidal-volume
  @level-quick
  @mode-differential
  Scenario: The emitters release exactly the exhaled tidal volume
    Given the nose and the mouth emitters over one breath
    Then the nose releases half a litre and the mouth nothing

  @id-job-control
  @level-quick
  @mode-differential
  Scenario: Progress reaches the total and an aborted signal cancels
    Given a field solved with a progress callback and with an aborted signal
    Then progress is reported up to the total and the aborted solve throws a cancellation

  @id-passengers
  @level-quick
  @mode-differential
  Scenario: A passenger breathes through its own emitter with its own tidal volume
    Given a carrier with a toddler
    Then both emitters release parcels and the toddler releases its own six breaths of 0.12 litre

  @id-loop-repeat
  @level-quick
  @mode-differential
  Scenario: A looping breath repeats the whole field one loop later
    Given a standing adult breathing with a period equal to the clip length
    Then the parcels and the pathlines one and two loops later equal the first

  @id-loop-differs
  @level-quick
  @mode-differential
  Scenario: Without a period the breath differs from loop to loop
    Given the same breath without a period
    Then the parcels of the next loop lie elsewhere

  @id-breath-fan
  @level-quick
  @mode-differential
  Scenario: The exhaled air fans out about the nozzle axis
    Given the pathlines of the nose breath
    Then their directions spread by more than 2 degrees and by less than the jet half-angle
