@capability-staffage-phenology
@oracle-numpy-staffage-phenology
@comparison-ordered-json-v1
Feature: A plant runs through its year from the weather alone
  The calendar of a habitat advances stage by stage from temperature sums, chill, day length and rain; the same calendar comes out right on both hemispheres and says why it stops in the tropics.
  A place is judged by the climate envelope and the native regions.

  THE REFERENCE is numpy for degree-day sums and threshold days, its own numpy run of calendar and verdicts over weather interpolated by scipy, shapely for points in regions and python-jsonschema for the habitat documents (🐍️.py).

  @id-degree-days
  @level-quick
  @mode-differential
  Scenario: Stage begins at the threshold day of the temperature sum
    Given a synthetic year of daily means
    When a calendar of a cold stage and a warmth stage runs
    Then both begin on the days numpy finds and the yearly warmth sum, the weighted chill days, the chill weights of single temperatures and the chill days of days with a diurnal range agree

  @id-regions
  @level-quick
  @mode-differential
  Scenario: A point in a region
    Given convex and concave rings with points inside and outside
    When the points are tested
    Then the verdicts equal those of shapely

  @id-habitat-documents
  @level-quick
  @mode-differential
  Scenario: Every habitat file conforms
    Given the habitat schema, the fixture habitat and every habitat file of the catalog
    When ajv and python-jsonschema validate them
    Then none is invalid and the fixture habitat has no semantic issue

  @id-calendar
  @level-quick
  @mode-differential
  Scenario: The calendar on both hemispheres and in the tropics
    Given the sample tree at Frankfurt, at Sydney cooled by five kelvin and at Singapore
    When its year is simulated
    Then the stages follow in order, spring comes half a year apart, the simulation takes under two milliseconds of processor time, Singapore reports the missing trigger and every stage begins on the day the reference finds

  @id-seasonless
  @level-quick
  @mode-differential
  Scenario: Years without seasons
    Given made-up calendars that run free, wait for winter, warmth or rain, or freeze, and chill-needing and tropical plants of the catalog in the wet tropics
    When their years are simulated
    Then each calendar day has one stage as numpy expects, chill-needing trees stay leafed and unsuitable with a reason, no plant at the contrasting stations has a stage shorter than two days or a leaf in frost, and every reason code has a title in both languages

  @id-suitability
  @level-quick
  @mode-differential
  Scenario: Verdicts of places
    Given the verdict vectors of the fixture and the hardiness zone vectors
    When each place is judged
    Then verdict and reason codes are those of the vector, every reason has both languages and planting days lie in the allowed temperatures and stages
