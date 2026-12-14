@capability-staffage-catalog-silhouette
@oracle-sharp-polygon-clipping-staffage-catalog-silhouette
@comparison-staffage-geometry-mm-v1
Feature: Every asset of the catalog is one body in its views and its volume
  One physical body per asset: in `presentation.defaultPose` at 1:50 the side elevation, the front elevation, the plan and the volume are projections of the same body. The bounding box of the volume is within 8 % of
  `dimensions` on every axis and the projection of the volume agrees with each depicted view with an IoU of at least 0.80, for all 152 assets, without an exemption (the fixture states none). The sweep over the assets runs in the cases `catalog-silhouette-shard-1` to `-N` and collects every finding before it fails.
  The drawing side is what `evaluate` draws: filled shapes as areas, open strokes and unfilled outlines at the true width of the member they draw (the volume gives that width; a stroke on the boundary of a body counts two
  cells wide inside it, one on nothing keeps its pen width). A view declared as a section is compared with the volume cut by the plane: the drawing shows every cut face, may fill what remains visible beyond the plane and
  may outline what lies in front of it (overhead and hidden lines), and shows nothing that is not there.

  THE REFERENCES (the registered oracle is sharp with polygon-clipping; the section of the cut faces is also read back through numpy and shapely, 🧰️support/🐍️oracles/✂️section.py) are sharp (librsvg rasterises the same polygons; within 0.06 of the owned raster), polygon-clipping (exact areas for five assets), a numpy and shapely mesh-plane section for the cut faces, the hand-computed
  areas and widths of the fixture and the physical dimensions of the asset.

  @id-catalog-found
  @level-quick
  @mode-differential
  Scenario: Every asset is found once and none is excused
    Given the catalog
    Then 152 assets or more are found, each once, and the fixture excuses none

  @id-cut-faces
  @level-quick
  @mode-differential
  Scenario: The cut face of a solid
    Given a box, a plate with a hole, a cylinder cut through its axis and a sphere cut off its centre
    When the plane cuts the tessellated solid
    Then the net area of the loops is the hand-computed area and equals the numpy and shapely section

  @id-member-widths
  @level-quick
  @mode-differential
  Scenario: The width of a drawn member
    Given a body mask and a stroke
    When the member of the stroke is measured
    Then a stroke on a bar is as wide as the bar, on the boundary of a plate two cells wide inside it, on nothing its pen width, beside a filled shape two cells wide and on a wide body the cap

  @id-shards-cover-every-asset-once
  @level-quick
  @mode-differential
  Scenario: The shards sweep every asset exactly once
    Given the assets of the catalog, the budget fixture of a case and the shard case folders `catalog-silhouette-shard-1` to `-N`
    When the assets are dealt into shards and the shard folders are read
    Then there is one shard folder per shard with the files of the one shared definition, every asset is in exactly one shard and no shard exceeds the budget

  @id-every-pose
  @level-long
  @mode-differential
  Scenario: An asset drawn from its body agrees in every pose
    Given an asset whose drawing holds a `body` shape, a part drawn from its body solids, as the fixture lists it under `everyPose`
    When it is measured in every pose that is no key pose at every authored scale
    Then the IoU of each view is at least the gate and the largest boundary distance at most two smallest features, as in its presentation pose
    And an asset is listed exactly when it draws such a shape

  @id-body-listing
  @level-quick
  @mode-differential
  Scenario: An asset is listed for every pose exactly when it draws a body shape
    Given every asset of the catalog and the `everyPose` list of the fixture
    When the authored representations are searched for a shape of kind body
    Then the assets that draw one are exactly the listed assets
