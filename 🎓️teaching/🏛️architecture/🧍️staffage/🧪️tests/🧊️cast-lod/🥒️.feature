@capability-staffage-lod
@oracle-ajv-staffage-lod
@comparison-ordered-json-v1
Feature: A cast is drawn at a level of detail chosen before anything is loaded
  A render profile names a level of detail. The level samples the same analytical state at canonical times and draws a subset of the same authored shapes; it never changes units, origin, anchors, scenario or the clock of the cast. The vectors live in `🧫️fixtures/🧊️cast-lod/🔣️.json`.

  THE REFERENCES are ajv (the levels file against its schema, the vectors of the fixture) and jsdom, which parses the exported frames of the full and the preview level at coinciding canonical times.

  @id-levels-file
  @level-quick
  @mode-differential
  Scenario: The levels file is valid and offers exactly the level ids of the twin
    Given the levels file and its schema
    When ajv validates the file
    Then it is valid and its level ids are those of the twin

  @id-resolved-levels
  @level-quick
  @mode-differential
  Scenario: A level resolves with a sample cap, roles and a revision, and bad parameters are refused
    Given the resolve vectors, the invalid vectors and four parameter sets
    When each level is resolved for the output rate of the job
    Then caps, roles and revisions are those of the fixture, different parameters give different revisions and every invalid vector is refused with its message

  @id-level-schedules
  @level-quick
  @mode-differential
  Scenario: A level samples the canonical clock without losing its endpoints
    Given the schedule vectors of looping clips, non-looping transients, a pose and the poster
    When each level is resolved for the output rate of the job
    Then a preview samples at most half the output rate and at most 90 frames, a non-looping clip keeps both end samples and a loop wraps in whole periods

  @id-every-cast-every-level
  @level-quick
  @mode-differential
  Scenario: Every course cast resolves at every level
    Given every cast of the course manifest
    When all three levels are resolved
    Then every schedule is monotone and inside the canonical clock and the full level is the canonical schedule

  @id-thermal-regions-painted
  @level-quick
  @mode-differential
  Scenario: The preview roles keep every thermal region painted
    Given every cast of the course manifest evaluated at time zero
    When only the preview roles are drawn
    Then every thermal region stays painted, every ground shape stays and the preview draws fewer shapes than the full level

  @id-sampled-frame
  @level-quick
  @mode-differential
  Scenario: A sampled frame carries exactly the full frame values
    Given a thermal walk cycle exported at the full, preview and poster levels
    When the preview frames are compared with the full frames at the same canonical times
    Then every shape carries the same fill and the logical descriptor is identical for every level

  @id-canonical-clock
  @level-quick
  @mode-differential
  Scenario: The canonical clock is the thinned frame schedule of the clip
    Given a clip of 100 s at 15 fps
    When the schedule is thinned
    Then it has 600 frames and the full level returns it unchanged
