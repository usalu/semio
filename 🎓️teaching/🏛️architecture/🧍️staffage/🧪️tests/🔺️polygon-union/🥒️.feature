@capability-staffage-polygon-union
@oracle-shapely-staffage-polygon-union
@comparison-ordered-json-v1
Feature: The polygon union never silently returns nothing
  `unionPolygons` returns the boundary of the union of polygons. Nearly collinear overlapping edges, knees and duplicate points (the profile of an agave leaf seen nearly edge-on) used to produce an empty result.
  The edges of all polygons are made an arrangement by iterated snap rounding at the resolution of the union (a tenth of a micrometre), and the boundary follows from the winding numbers of its faces, so coincident, collinear and nearly touching edges are no special cases.

  THE REFERENCE is shapely `unary_union` (GEOS), which shares no code with the owned union: the number of rings and the area (to five significant digits) of every vector must equal it. The subject also holds every area against the independent library polygon-clipping within the relative tolerance of the fixture.

  @id-agave-profiles
  @level-quick
  @mode-differential
  Scenario: The agave leaf profiles
    Given the sweeps of the agave leaf profiles that used to return no ring, the sole of a jogger and the notched faces of a date palm vane, a bamboo tuft and a hosta petiole
    When their union is built
    Then its area and its number of rings equal the shapely union

  @id-frost-sag-leaf
  @level-quick
  @mode-differential
  Scenario: A long thin leaf whose boundary has runs of closely spaced vertices
    Given the 19 sweep polygons of an agave leaf in the frost-sag pose at 1:100, which made the exact slab union fail by a hair
    When their union is built
    Then its area equals the union of the independent library polygon-clipping, and the straight vertices dropped from its boundary never collapse a curve

  @id-thin-slivers
  @level-quick
  @mode-differential
  Scenario: Slivers thinner than the resolution of the union
    Given the strokes of a herring gull in the landing clip and of a seated worker in the settle-back clip, which contain quads only 20 to 40 nanometres wide
    When their union is built
    Then it neither fails nor changes the area beyond the independent library polygon-clipping, and a lone sliver gives an empty union

  @id-nanometre-coincident-edges
  @level-quick
  @mode-differential
  Scenario: Edges that coincide to within a few nanometres
    Given strips of a swing chain and a vacuum nozzle that lie edge to edge with offsets of 7 to 70 nanometres, and a whisker stroke flattened into steps of nanometres
    When their union is built
    Then it is one ring of the area polygon-clipping finds

  @id-non-parallel-overlaps
  @level-quick
  @mode-differential
  Scenario: Overlapping edges a few nanometres apart that are not exactly parallel
    Given the prism faces of an extruded sleeve of a kneeling gardener and of an extruded shape of a parent with a stroller seen along their profile, whose overlapping long edges lie 2 to 65 nanometres apart at an angle above a billionth
    When their union is built
    Then the union is one ring of the area polygon-clipping finds

  @id-micrometre-resolution
  @level-quick
  @mode-differential
  Scenario: Edges that lie a fraction of a micrometre apart, at the limit of the resolution
    Given two faces of a skinned quilt prism of a sleeping person that share one edge and whose opposite edges lie 0.22, 0.49 and 0.55 micrometres apart, the same faces moved so that corners nearly meet or poke through an edge, and five strips of a rain poncho
    When their union is built
    Then vertices and edges within the resolution of each other are joined, and the union is one ring of the area polygon-clipping finds

  @id-near-vertical-prisms
  @level-quick
  @mode-differential
  Scenario: Prism faces that stand within nanometres of the vertical
    Given the faces of a shank prism of a pregnant person swept along the bone normal with one profile edge along the bone, whose sweep edges stand 0.5 to 23 nanometres off the vertical in the front view, and the faces of a hand prism of a tour guide seen along its profile with its two end outlines as slivers of 2 micrometres
    When their union is built
    Then the union is one ring of the area shapely and polygon-clipping find

  @id-fine-detail
  @level-quick
  @mode-differential
  Scenario: Detail that is small but wider than a sliver
    Given a square of twenty micrometres and a square with a triangle that sticks eight micrometres out of one edge, and the faces of a fire door leaf whose boundary starts beside a vertex 0.3 micrometres away
    When their union is built
    Then each keeps the area shapely and polygon-clipping find

  @id-unclosed-states
  @level-quick
  @mode-differential
  Scenario: Published states whose union closed no boundary
    Given the outlines of a parent with a stroller tilting at a kerb and of a person pushing a bicycle in three walking poses at 1:50, whose edges run within a fraction of a micrometre of each other
    When their union is built
    Then it closes and has the area of the shapely and the polygon-clipping union

  @id-seeded-degeneracies
  @level-quick
  @mode-differential
  Scenario: Seeded degenerate polygons
    Given 600 seeded sets of rectangles with shared and overlapping edges, fans of hair-thin triangles and triangles of a coarse lattice, their coordinates off by up to half a micrometre
    When their union is built
    Then every union closes and has the area of the shapely and the polygon-clipping union

  @id-dangling-outline
  @level-quick
  @mode-differential
  Scenario: Parts of an outline without width stay in the drawing
    Given the outlines of a ladder frame carried at 1:500, whose rails run on past the area of the frame as lines there and back
    When their union is built
    Then it has the area and the extent of the shapely union, which keeps those lines

  @id-independent-area
  @level-quick
  @mode-differential
  Scenario: The area the boundary is held against
    Given every profile, published state and outline of the fixture
    When the covered area is computed by vertical slabs, without the arrangement
    Then it is the area of the shapely union

  @id-duplicate-points
  @level-quick
  @mode-differential
  Scenario: Duplicate points do not matter
    Given a square with a doubled corner and a closing point
    Then its union is the square

  @id-no-area
  @level-quick
  @mode-differential
  Scenario: Polygons without area give an empty union and no error
    Given three collinear points
    Then the union is empty

  @id-bead-masses
  @level-quick
  @mode-differential
  Scenario: A mass of overlapping beads loses no ellipsoid
    Given masses of two to seven ellipsoids, each a bead of elliptic sections 2, 4 or 13 degrees apart across a tilted view, and the convex hull of every two consecutive sections
    When the bodies are united
    Then the area and the extent equal those of the shapely union and the area equals that of the polygon-clipping union
