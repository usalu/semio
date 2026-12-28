@capability-staffage-volumes-rules
@oracle-trimesh-staffage-volumes-rules
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: The volumes of an asset are judged per scale and per mode by fifteen rules with measurements
  Every preset scale of an asset has its own handcrafted volume (`volumes[scale]`: `body`, `thermal`, `structure`, `decisions`, or `unavailable` exactly where the representation is). `checkVolumes(asset, { scale?, rules? }, operation)`
  returns findings with the rule, the scale, the list and the failing measurements; `measureVolumes` returns every measurement with its limit. The rules: `volumes-availability`, `volumes-silhouette` (IoU at least 0.92 and
  Hausdorff at most two smallest features against the filled 2D shapes of the same scale in the elevation, the front and the plan), `volumes-bounds` (the bounding box within one feature of `dimensions`), `volumes-feature` (no solid
  thinner than the smallest feature of the scale, each scale judged on its own, except declared thin sheets (`sheet: true`, or a thermal layer gauge), which are judged by their two large extents), `volumes-monotonic` (solids and triangles never grow towards coarser scales and one of them drops), `volumes-cross-scale` (IoU at least 0.85, Hausdorff
  at most two features of the coarser scale, union volume within 15 %), `volumes-thermal-coverage` (every region, layer shell and emitter has a solid, outer area within 15 % at 1:50 and 30 % coarser, inside the body box grown by
  one feature), `volumes-structure-coverage` (every eligible bone, member shape and support has a solid, members inside the silhouette, supports on the ground or at their anchor), `volumes-bones`, `volumes-solids`, `volumes-copied`, `volumes-slender`, `volumes-views-disagree` and `volumes-connected` (one connected body, closed load paths; scenarios in `../🧊️volumes-connected`).
  Expensive rules report progress and stop when cancelled.

  THE REFERENCES are the hand-computed cuboids of the fixture, shapely (unions and Hausdorff distances of the projected triangles) and trimesh (volumes and outer areas by point containment), fed with the very triangles of the kernel.

  @id-limits-design
  @level-quick
  @mode-differential
  Scenario: The limits are those of the design
    Given the thresholds of the design
    When the owned limits and the rule ids are compared with them
    Then the owned limits and the fifteen rule ids equal them, the smallest features are 7.5, 15, 30 and 75 mm at 1:50, 1:100, 1:200 and 1:500 and every finding has a rule, a path and a bilingual message

  @id-closed-part-containment
  @level-quick
  @mode-differential
  Scenario: Closed-solid containment is limited to the relevant component of a translated assembly
    Given boxes, sample points and a translated assembly of copies
    When the point containment is asked
    Then only the components that can contain the point are tested and it equals the box containment of three.js, merged and separated copies alike

  @id-sample-satisfies
  @level-quick
  @mode-differential
  Scenario: The sample figure satisfies the rules and covers every item
    Given the sample figure with its handcrafted four-scale volumes
    When every rule is checked at the scales of the vectors
    Then the baseline reports nothing, covers every item, shows the measurement behind every limit and agrees with `validateAsset`

  @id-broken-variants
  @level-quick
  @mode-differential
  Scenario: One broken variant per rule
    Given the sample figure with one defect per rule, such as a head grown past the dimensions or a foot bone without a body solid
    When the volumes are checked
    Then the rule reports a finding at the scale of the defect, in English and German, a measured value moves the wrong way against the baseline and only the rules and the scale asked for are reported

  @id-fine-scale-tolerance
  @level-quick
  @mode-differential
  Scenario: The fine-scale body area diagnostic uses the physiological tolerance
    Given the sample figure with the foot region declared as 2 square metres
    When the thermal volume coverage is checked at 1:50
    Then the foot-area finding states its applied 30 percent limit in English and German

  @id-copied
  @level-quick
  @mode-differential
  Scenario: A scale that is a copy of the finer one is flagged
    Given the lists of the sample figure and the vectors of copied, subset and distinct lists
    When `volumes-copied` and `compareSolidLists` judge them
    Then every list gets its kind, the filtered copies of the sample are flagged and an authored and a references-only variant are accepted

  @id-exposed-bands-winding
  @level-quick
  @mode-differential
  Scenario: Exposed area, bands and winding equal the hand values
    Given cuboids with hand-computed exposed areas, eroded and dilated unit cubes and a self-crossing star
    When the owned exposed area, band volumes and non-zero winding fill are measured
    Then they equal the hand values within the tolerance of the raster

  @id-typified-row
  @level-quick
  @mode-differential
  Scenario: A typified row is compared with the row it stands for through their common envelope
    Given 13 rods of 12 mm at 75 mm pitch at the finer scale and 4 posts of 75 mm at 0.275 m pitch on the same bone at the coarser scale, and an envelope prism over a lattice of bars
    When the posts are declared `envelope` and the two scales are compared
    Then the convex hull of the posts is compared with the convex hull of the rods (IoU 0.9 / 0.912 = 0.986842, as shapely finds) and without the declaration the posts fail against the rods

  @id-tiled-measures
  @level-quick
  @mode-differential
  Scenario: The same IoU and distances are measured in tiles as on one raster
    Given two displaced cuboids and a view of the sample figure
    When they are measured on one raster and in tiles
    Then the tiled and untiled measures agree

  @id-translated-components
  @level-quick
  @mode-differential
  Scenario: Translated components and their thermal references
    Given 38 cubes of side 0.1 metres, placed 0.1 or 0.2 metres apart along one axis
    When the thermal entry refers to the body geometry
    Then body and thermal use the same posed vertices and triangle indices, separated copies can be oriented independently, touching copies use the topology of the assembled mesh, a section projects each full-body face once and both forms preserve the 2.28 square metres of triangle surface and match explicit expansion

  @id-repeated-solids
  @level-quick
  @mode-differential
  Scenario: Repeated solids match the reference tessellation
    Given the repeated solid in the sample figure and the volume reference quality
    When the solid is instanced in the pose and tessellated directly by the kernel at that quality
    Then both have the same triangle indices and all corresponding world positions agree within one nanometre, and the triangle count at the fixed quality does not depend on the radius

  @id-support-anchors
  @level-quick
  @mode-differential
  Scenario: Exactly one support solid stands for each support anchor
    Given the sample figure with a missing support solid, a solid with a wrong anchor name and a valid one
    When the structure coverage is checked
    Then the missing and the wrong anchor are reported and the valid one is accepted

  @id-breath-outlet
  @level-quick
  @mode-differential
  Scenario: A breath outlet retains its declared physical face dimensions
    Given a 2 mm physiological outlet on the head and a 0.64 mm normal thickness
    When comparing the thermal aperture with its declaration
    Then both the ellipsoid and the extruded oval retain their thickness at 1:50 and untagged, misplaced, undersized and ordinary device solids retain the print feature check

  @id-elliptical-member
  @level-quick
  @mode-differential
  Scenario: An internal structural member has a measured elliptical section
    Given a narrow loft whose section area, extreme fibre and second moment agree with the mechanical member
    When the feature rule measures it
    Then the rendered member retains its physical gauge and conflicting section data fail the feature check

  @id-sheet-gauge
  @level-quick
  @mode-differential
  Scenario: A broad sheet retains the gauge of its thermal material
    Given a triangular sheet of cloth gauge, bound or not to the thermal material and declared `sheet` or not
    When the feature rule measures it
    Then a bound sheet keeps its physical gauge and an unbound broad sheet passes only when it declares `sheet`

  @id-tissue-merge
  @level-quick
  @mode-differential
  Scenario: Physical tissue remains measurable when the printed drawing merges its region
    Given a 1:50 figure with a two-millimetre thermal tissue solid attached to the head
    When its region is drawn individually and then merged with adjacent tissue in every drawing on that bone
    Then the paper feature rule finds the undersized solid once, the digital solid retains its real diameter and texture and slender solids are exempt from the feature rule

  @id-outlines
  @level-quick
  @mode-differential
  Scenario: An unfilled closed outline that the 3D fills counts as filled
    Given the sample figure with unfilled closed outlines
    When the silhouette is measured
    Then the IoU and the boundary distances equal those of the filled shape

  @id-tool-owner-defects
  @level-quick
  @mode-differential
  Scenario: The defects of the tool owner are measured as designed
    Given a ring with a disc of another region, an open skin above a solid, a face 2 mm above a contact plane, a layered thermal shell and an open stroke
    When the exposed areas, the closedness and the view agreement are measured
    Then only closed meshes bury, a layered shell is exempt from the feature rule and open strokes are widened to their pen

  @id-views-place
  @level-quick
  @mode-differential
  Scenario: Two views must place the asset alike, not only give it the same extent
    Given the sample at 1:100 whose plan is one rectangle of the length of the side elevation, moved ahead by 10 mm and by 50 mm
    When the views are compared
    Then the extents agree and the place differs by the shift against a limit of 15 mm, as the bounds of shapely say, and it is accepted at 10 mm and a finding at 50 mm

  @id-small-regions
  @level-quick
  @mode-differential
  Scenario: Small regions skip the per-region area comparison
    Given the sample figure with a foot region of 0.0001 square metres
    When the thermal volume coverage is measured
    Then the per-region comparison is skipped and the region stays in the total

  @id-total-surface
  @level-quick
  @mode-differential
  Scenario: The total component area is measured with pose-dependent exposure
    Given two stock boxes declared with the total area basis
    When the thermal coverage is measured
    Then the complete stock is measured, internal joints are excluded and a wrong declaration is rejected

  @id-area-basis
  @level-quick
  @mode-differential
  Scenario: A leaf region declares its area basis
    Given the sample figure with and without `areaBasis` on the head region
    When the asset is validated and the coverage measured
    Then an undeclared leaf is reported and a declared one is exempt from the exposed-area comparison

  @id-envelope-area
  @level-quick
  @mode-differential
  Scenario: Envelope solids give coverage but leave the porous hull out of the sums
    Given the sample figure with an envelope solid for a region
    When the thermal outer areas are measured
    Then the region keeps its coverage, the hull is out of the sums and the per-region area at 1:50 is measured only for regions without envelope solids

  @id-section-retained
  @level-quick
  @mode-differential
  Scenario: A section declares the retained side
    Given the hand scene of three cuboids cut at plane 0 in each view
    When the retained half is far by default, far or near
    Then the areas equal the hand values, agree with the halves cut by trimesh and shapely and change the silhouette measurement of an authored section view

  @id-emitters-bands
  @level-quick
  @mode-differential
  Scenario: Emitters, huge bands and the names of the solids behind a finding
    Given the sample figure with emitter-tagged solids, a body of 12 m and subpixel body triangles
    When the areas, bands, projected distances and findings are measured
    Then an emitter-tagged solid is out of the exposed area, only the start of an emitter must lie in the body box, a band keeps one cell, subpixel faces are measured against three.js and a containment finding names the worst member

  @id-burial
  @level-quick
  @mode-differential
  Scenario: Burial is sampled over the area of a face
    Given a laptop on a table top
    When the exposed area of the top is measured
    Then the footprint of the laptop is buried and not the two big triangles of the whole top

  @id-outer-area
  @level-quick
  @mode-differential
  Scenario: The outer area of a region is the surface of the union of its own solids
    Given overlapping boxes with a hand-computed outer surface and the sample figure
    When the outer area is measured
    Then it equals the hand value and the surface samples of trimesh, faces covered by other regions stay in and the exposure is measured beside it

  @id-hollow-part
  @level-quick
  @mode-differential
  Scenario: A hollow part is judged by its overall extents
    Given a closed loft of a wire and a cup with a 0.2 mm wall
    When the extents and the feature rule are measured
    Then the section path and wire diameter are the hand values and the cup reads 80 mm without a thin-solid finding

  @id-porous
  @level-quick
  @mode-differential
  Scenario: Exchange regions are porous masses
    Given the sample figure with an exchange region
    When the silhouette, the union volume and the exposure are measured
    Then the outline is soft, the union volume is never compared more strictly and the solids bury nothing

  @id-stroke
  @level-quick
  @mode-differential
  Scenario: A slender solid is drawn as a stroke
    Given bars of the vectors drawn as slender solids at the pen
    When the area is measured on a raster
    Then it equals the hand value and the buffered centre lines of shapely

  @id-section-spine
  @level-quick
  @mode-differential
  Scenario: A thin curved loft is stroked along its sections
    Given a slender loft of small round sections along a long arc, too thin and too sparse for its mesh to give the arc
    When it is drawn as strokes
    Then every stroke is as wide as the section and the area equals the hand value and the buffered path of shapely

  @id-raster-resolution
  @level-quick
  @mode-differential
  Scenario: Every raster measure is independent of the resolution
    Given the sample, a section view and unfilled outlines
    When IoU, p95 and Hausdorff are measured at 600, 900 and 1200 cells, tiled and untiled
    Then IoU stays within 0.03 and p95 within 2.5 cells and the banded path reads what the whole raster reads

  @id-tangent-closing
  @level-quick
  @mode-differential
  Scenario: Solids that touch exactly leave no hairline in the silhouette raster
    Given a roof and a bar that touch exactly or leave a gap
    When the raster is sealed
    Then the row of cells between the solids is closed only below a quarter cell, as the morphological closing of shapely says

  @id-follow-width
  @level-quick
  @mode-differential
  Scenario: A slender solid is drawn at the width of the 2D shape it follows
    Given a bar and the drawn shapes of the vectors
    When the area is measured
    Then it equals the hand value of the pen-widened centre line

  @id-hoop-centre-line
  @level-quick
  @mode-differential
  Scenario: The centre line of a closed hoop is its path
    Given a tube swept along a closed hoop
    When the centre line is found and the hoop drawn
    Then its length is the path (Pappus, as trimesh and shapely find), its thickness the tube, it qualifies as slender and it is drawn as the annulus of shapely

  @id-body-edge
  @level-quick
  @mode-differential
  Scenario: The centre line of the outline of a body is the body edge
    Given a plate of 1 m x 0.6 m with a rim wire of 10 mm along its edge and a closed unfilled outline of 80 mm pen around both
    When the slender wire is drawn for the comparison
    Then it keeps its 10 mm (0.6051 m² with the plate, as shapely finds) instead of the pen (0.6464 m²), and around the wire alone the outline encloses a void and the wire is drawn at the pen (0.0864 m²)

  @id-min-width
  @level-quick
  @mode-differential
  Scenario: The smallest width of a shape turned off the axes is its true cross extent
    Given the shapes of the vectors
    When the smallest width is measured
    Then it equals the hand value and the minimum rotated rectangle of shapely and is never larger than the box around the shape

  @id-progress-cancel
  @level-quick
  @mode-differential
  Scenario: Expensive rules report progress and stop
    Given a check of the silhouette
    When it runs and when the signal is aborted
    Then progress reaches its total and the aborted run throws

  @id-geometry-cuboids
  @level-quick
  @mode-differential
  Scenario: The geometry equals the hand values on cuboids
    Given cuboids with hand-computed volumes and areas
    When the owned union volume, outer area, IoU and Hausdorff distance are measured
    Then they equal the hand values

  @id-geometry-independent
  @level-quick
  @mode-differential
  Scenario: The geometry equals independent implementations
    Given the cuboids and the triangles of the sample figure
    When the owned union volume, outer area, IoU and Hausdorff distance are compared with trimesh and shapely
    Then they agree within the tolerance of the raster

  @id-amended-measures
  @level-quick
  @mode-differential
  Scenario: The amended measures equal shapely, trimesh and scipy
    Given exposed boxes, a band, a star outline and two displaced cuboids
    When the exposed area, the eroded and dilated volumes, the non-zero outline and the tolerant IoU are compared
    Then they agree with trimesh, scipy and shapely

  @id-authored-volumes
  @level-quick
  @mode-differential
  Scenario: The sample has an authored volume for every authored representation
    Given the sample figure
    When the volumes are read
    Then every authored representation has an authored volume with all three lists
