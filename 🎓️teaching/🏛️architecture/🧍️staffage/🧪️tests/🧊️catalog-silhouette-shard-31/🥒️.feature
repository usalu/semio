@capability-staffage-catalog-silhouette
@oracle-sharp-polygon-clipping-staffage-catalog-silhouette
@comparison-staffage-geometry-mm-v1
Feature: Shard 31 of the catalog silhouette sweep agrees in every view
  The assets of shard 31 (dealt round-robin from the catalog, so the shards together sweep every asset once) are measured exactly as in `catalog-silhouette`: the bounding box of the volume within 8 % of `dimensions`, the IoU of each view at least 0.80 and the largest boundary distance at most two smallest features, at every authored scale.
  The sweep never stops at the first faulty asset: it collects every finding (asset, scale, view, measured and declared) and fails once at the end with the whole list.

  THE REFERENCES are sharp (librsvg rasterises the same polygons, within 0.06 of the owned raster) and polygon-clipping (exact areas for the assets of the fixture).

  @id-asset-agreement
  @level-long
  @mode-differential
  Scenario: Each asset of the shard agrees in each view
    Given an asset in its presentation pose
    When its volume is tessellated, carried by the bone frames and projected into the three views
    Then the bounding box is within 8 % of the dimensions, the IoU of each view is at least 0.80 and the sharp rasterisation agrees within 0.06

  @id-every-pose
  @level-long
  @mode-differential
  Scenario: An asset of the shard drawn from its body agrees in every pose
    Given an asset whose drawing holds a `body` shape, a part drawn from its body solids, as the fixture lists it under `everyPose`
    When it is measured in every pose that is no key pose at every authored scale
    Then the IoU of each view is at least the gate and the largest boundary distance at most two smallest features, as in its presentation pose
