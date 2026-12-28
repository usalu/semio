@capability-staffage-three-views
@oracle-shapely-staffage-three-views
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Shard 10 of the three-views sweep draws every pose, clip and scale of its units in all three views
  The units of shard 10 (the authored scales of the catalog assets, packed by estimated work) are swept exactly as in `three-views`; the shards together sweep every authored scale of every asset once.

  THE REFERENCE is shapely: it measures the exported extents of every pose and clip instant and applies the consistency rules to the default pose of each unit.

  @id-every-instant
  @level-long
  @mode-differential
  Scenario: Every pose and clip instant is drawn in every view
    Given every pose and six instants of every clip of the authored representations of the shard
    When the three views are evaluated
    Then each view has geometry with finite bounds

  @id-default-pose-one-object
  @level-long
  @mode-differential
  Scenario: The three views of the default pose are one object
    Given the default pose of every authored representation of the shard
    When the extents of the views are compared
    Then the elevation x equals the plan x, the elevation y equals the front y, the front x equals the plan y and the sizes match the dimensions
