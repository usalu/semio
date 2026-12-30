@capability-staffage-season
@oracle-shapely-staffage-season
@comparison-ordered-json-v1
Feature: A plant goes through its year as a plain asset
  A season file thins, resizes and dresses the tissues of a plant and adds parts on the same rig; the transform gives an asset that everything downstream reads unchanged.

  THE REFERENCES are an independent rank of the solids, numpy for centroids, pivots and the colour mix, shapely for the resized projections and python-jsonschema for the season schema (🐍️.py).

  @id-ranks
  @level-quick
  @mode-differential
  Scenario: A falling share drops a nested set
    Given ids and shares from the vectors
    When the solids are ranked
    Then the kept sets are those of the reference and each lies in the next

  @id-organs
  @level-quick
  @mode-differential
  Scenario: Solids of one organ keep and leave together
    Given solids named after their organ, solids tagged with one and numbered segments of blades
    When they are grouped
    Then the organs equal those of the reference and each carries one rank

  @id-resize
  @level-quick
  @mode-differential
  Scenario: A solid is resized about its pivot through its transform
    Given boxes and a polyhedron with rotation, scale and translation and a repeated box
    When they are resized about their centroid or their point at the bone axis
    Then pivot, surface and the three projections equal those of numpy and shapely

  @id-blend
  @level-quick
  @mode-differential
  Scenario: A pair of materials blends by eighths
    Given two coloured materials
    When they are blended at every step
    Then the colours equal the mix numpy computes and each step has one id

  @id-schema
  @level-quick
  @mode-differential
  Scenario: The season schema judges files
    Given the lavender season and broken variants
    When ajv and python-jsonschema judge them
    Then the verdicts agree with the vectors

  @id-stages
  @level-quick
  @mode-differential
  Scenario: Every stage drops the solids of its shares
    Given the lavender season on the catalog plant
    When every stage is applied
    Then the solids gone from the 1:50 body are those of the reference

  @id-seasoned
  @level-quick
  @mode-differential
  Scenario: The seasoned asset keeps the rig, offers season-free poses and shuts off what is gone
    Given the lavender season on the catalog plant
    When the authored stage, the winter stage and a state without flowers are applied and a part is moved off the plant
    Then the authored geometry is the asset's own, poses are titled by stage, the empty region is shut and the loose part is named

  @id-colour
  @level-quick
  @mode-differential
  Scenario: A filled shape without a material takes a daylight colour
    Given shapes bound by a region, claimed by a tissue or bound by neither
    When their material is resolved
    Then it is that of the region, the tissue or the main solids of the bone as numpy measures them, and no shape of the lavender stays grey

  @id-exact
  @level-quick
  @mode-differential
  Scenario: An entry ending in a dollar is a whole id
    Given ids that are prefixes of each other
    When tissues name them with and without the dollar
    Then the members are those of the reference

  @id-girth
  @level-quick
  @mode-differential
  Scenario: A girth thickens a solid across its bone axis
    Given solids plain, turned about and against the bone and repeated
    When a girth is applied
    Then surface and the three projections equal those of numpy and shapely

  @id-axis
  @level-quick
  @mode-differential
  Scenario: An organ keeps its place under a girth
    Given organs around the axis and beside it
    When their line is found
    Then it is the axis or the nearest point numpy finds

  @id-strokes
  @level-quick
  @mode-differential
  Scenario: A stroke follows its organ
    Given a polyline on a bone
    When it is resized and widened
    Then its points equal the shapely affine images

  @id-pose
  @level-quick
  @mode-differential
  Scenario: A stage or weather shows its own pose
    Given a season naming poses for a stage and weathers
    When states of rising strength are applied
    Then the default pose and its snow load are those of the reference and an unknown pose is refused

  @id-courses
  @level-quick
  @mode-differential
  Scenario: A course runs through its values
    Given constants and courses of two to five values
    When they are read at rising progress
    Then the values equal the numpy interpolation

  @id-hang
  @level-quick
  @mode-differential
  Scenario: A solid reaches the plant or rests on the ground
    Given solids in a chain from a trunk, litter and one in the air
    When the attachment rule reads them
    Then only those of the box distance of numpy stay loose

  @id-layers
  @level-quick
  @mode-differential
  Scenario: An organ is drawn where hidden-surface removal would show it
    Given two overlapping spheres and berries on, behind, before and beside them
    When each is set into the draw order by the cells it shares
    Then it lies over or under each sphere as the analytic ray and sphere intersection of numpy says, however near the other sphere reaches elsewhere

  @id-limbs
  @level-quick
  @mode-differential
  Scenario: A drawn shape depicts its bone and the limb of its name
    Given limb shapes drawn on the parent bone while their solid sits on the child bone and leaf specks on a bone without leaf solids, and bark lines that name no solid
    When the depicted solids and the surfaces in the draw order are asked
    Then they are those of the reference

  @id-carrier
  @level-quick
  @mode-differential
  Scenario: An organ hangs on its own twig
    Given a catkin at a twig end that a passing tuft also touches
    When the organs are hung
    Then the hanging points equal the nearest corners numpy finds on the wood and the lasting twigs

  @id-styles
  @level-quick
  @mode-differential
  Scenario: A seasoned plant draws in every rendition style
    Given the lavender season and its renditions
    When every style draws every stage
    Then no style is refused and no part floats beside the body of its rendition

  @id-words
  @level-quick
  @mode-differential
  Scenario: A season word is found at the start of a German word
    Given texts with season words inside and at the start of words
    When the season rule reads them
    Then it finds those the reference finds

  @id-sight
  @level-quick
  @mode-differential
  Scenario: What a mass hides is left out, what still shows is kept
    Given twigs, a limb and berries before, behind, inside and beside a sphere
    When the view is rastered
    Then each is shown wholly, partly or not at all as the analytic ray and sphere intersection of numpy says

  @id-weathered
  @level-quick
  @mode-differential
  Scenario: Weather dresses tissues and parts over a course of materials
    Given a material course, a tint, weather factors on a part, a part that lies on a tissue, a part confined to other stages and a part that inherits from a tissue
    When states of rising progress and weather are dressed
    Then shares, sizes and materials are those of the reference

  @id-worn
  @level-quick
  @mode-differential
  Scenario: An outline of many solids takes the colour that covers most of it
    Given many thin bark stems and fewer large leaf masses
    When the material of their common outline is chosen
    Then it is the one of the largest surface numpy measures

  @id-kept
  @level-quick
  @mode-differential
  Scenario: What no season touches stays drawn
    Given the lavender season on the catalog plant
    When every stage is applied
    Then every filled authored shape outside the tissues is still drawn

  @id-plane
  @level-quick
  @mode-differential
  Scenario: A cut line comes back into the plane of its bone
    Given bones seen straight, turned and edge-on
    When a point of the view is read in their plane
    Then it is the one numpy solves for

  @id-kin
  @level-quick
  @mode-differential
  Scenario: A rendition solid no tissue names takes after its nearest neighbour
    Given solids of the asset in tissues and rendition solids under other names
    When their tissue is asked
    Then it is that of the nearest solid of their material and a comparable size as numpy measures it

  @id-heirs
  @level-quick
  @mode-differential
  Scenario: A leaf or flower part takes its weather from the tissue of its colour
    Given parts of leaf and wood regions in their colours and tissues in theirs
    When their heirs are asked
    Then they are those numpy finds nearest in colour

  @id-width
  @level-quick
  @mode-differential
  Scenario: A narrow shape is known by its mean width
    Given squares, slivers, a ring, two bars, a flat triangle and nothing
    When their mean width is measured
    Then it is twice the area over the edge as shapely measures it

  @id-underlayer
  @level-quick
  @mode-differential
  Scenario: A silhouette beneath a crown goes with the crown
    Given the small-leaved lime, whose plan lays a bark outline under its leaf masses
    When its leaves are gone
    Then the outline far larger than its limbs is drawn no more

  @id-mixed
  @level-quick
  @mode-differential
  Scenario: Every mass keeps its own colour
    Given the apple tree whose crown masses belong to several tissues
    When its stages dress them differently
    Then no outline of one mass wears another colour than that mass

  @id-outlived
  @level-quick
  @mode-differential
  Scenario: No rendition keeps foliage the plant has dropped
    Given the multi-stem birch in its five styles
    When every stage is applied
    Then where the tissues holding a leaf or flower material have a share of 0 none of it is left in any rendition
