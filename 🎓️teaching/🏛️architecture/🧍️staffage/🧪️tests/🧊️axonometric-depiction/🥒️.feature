@capability-staffage-axonometric-depiction
@oracle-ajv-mathjs-staffage-axonometric-depiction
@comparison-ordered-json-v1
Feature: The axonometric view depicts the 3D volume in the seven representations
  The depiction of the sample figure with viewpoint axonometric is a normal DrawingScene in all seven representations, paints the colours of the planar views, follows pens and levels of detail, poses the volume by the evaluated state and is exported by the same command line, cast manifest and sheet.

  THE REFERENCES are independent of the owned depiction: ajv judges the scene metadata, ids, sheet coordinates and clip difference against schemas the oracle states, mathjs computes the tessellation tolerance and the pens, fast-xml-parser reads the sheet SVG, and the hand-computed numbers of the fixture state the bands, shades and join length. The subject additionally runs every assertion of the former vitest file.

  @id-normal-scene
  @level-quick
  @mode-differential
  Scenario: A normal DrawingScene at every preset scale
    Given the sample figure in the stand pose
    When every view is depicted at 1:50, 1:100, 1:200 and 1:500 with viewpoint axonometric
    Then the scene has finite geometry on the sheet, unique item ids, the isometric camera and its axis scales in the metadata
    And the result is deterministic and equal through depict and depictAsync, and dimetric and free cameras go through the same path

  @id-colours
  @level-quick
  @mode-differential
  Scenario: The colours are those of the planar views and of the 3D model
    Given the same evaluated state drawn in elevation, axonometric with flat shading, and as a neutral model
    When fills, opacities, hatch patterns, values and legends are compared per solid
    Then they are equal, and the banded solid views use the four documented bands with the brightest band exact

  @id-narrow-tone
  @level-quick
  @mode-differential
  Scenario: A narrow solid is outlined in its own tone
    Given a blade a few pens wide and a broad block of the same coloured material side by side
    When they are drawn in the light and the dark solid view and in the line view
    Then in the solid views the blade is outlined in its fill deepened toward the ink as mathjs mixes it and the block in ink, and in the line view both are ink

  @id-pens-lod-scale
  @level-quick
  @mode-differential
  Scenario: Pens, level of detail and scale
    Given the authored pens and the individually authored volume of each preset scale
    When lines and fills are drawn
    Then every line has the pen of its solid's role times 1, 1/2 or none by view and scale
    And each scale draws its own body solids, the thermal view the thermal solids and the forces view the structure solids of the scale, the tessellation tolerance follows the scale, the overall dimension is the true height and the ground outline is to scale along the axes, and ground modelled over the whole footprint replaces it

  @id-pose
  @level-quick
  @mode-differential
  Scenario: The volume is posed by the evaluated state
    Given the stand pose and a stride
    When the posed vertices are compared with the kernel's pose of the neutral model
    Then every vertex of every bone is found, and a clip instant differs from the pose

  @id-lines
  @level-quick
  @mode-differential
  Scenario: Interpenetration and creases
    Given two crossing bars and a cube
    When joins and edges are found
    Then the join curves have the hand-computed length and lie on both surfaces, a face-on cube has four silhouette edges and a turned cube one crease

  @id-progress
  @level-quick
  @mode-differential
  Scenario: Progress and cancellation
    Given an expensive depiction
    When it runs with a progress callback and an abort signal, synchronously and asynchronously
    Then progress is monotonic from 0 to 1000 permille with bilingual labels, an aborted signal throws its reason, and the event loop runs between steps

  @id-sheet-cell
  @level-quick
  @mode-differential
  Scenario: The fourth cell of the multiview sheet
    Given a first-angle and a third-angle sheet with the axonometric view
    When the cells are placed
    Then the axonometric cell lies in the free quadrant at the same scale and the SVG and CAD sheet state it, and a sheet cannot mix scales

  @id-cad-scene
  @level-quick
  @mode-differential
  Scenario: The CAD scene is the visible linework in the picture plane
    Given the axonometric CAD scene of the sample figure
    When its layers and a structural result are read
    Then it has hidden-line-clean outlines on the role layers, the ground, finite coordinates, the pens as lineweights and the structural arrows

  @id-cli-cast-python
  @level-quick
  @mode-differential
  Scenario: Command line, cast manifest and Python consumer
    Given --viewpoint axonometric with --camera and --views, and a cast of the axonometric viewpoint
    When the arguments and the manifest are validated
    Then they are accepted with their file names, nonsense is refused in both languages, and the Python consumer offers the viewpoint
