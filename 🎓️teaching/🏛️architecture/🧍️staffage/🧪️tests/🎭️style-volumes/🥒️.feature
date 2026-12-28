@capability-staffage-style-volumes
@oracle-python-jsonschema-staffage-style-volumes
@comparison-ordered-json-v1
Feature: A style has its own handcrafted 3D body
  A rendition (`🗂️catalog/<category>/<asset>/🎭️styles/<style>/🔣️.json`) holds `volumes`, keyed exactly like its `representations`: the 3D body of each scale, a list of solids on the
  bones of the asset (every kernel solid kind and validator of `semio.staffage/v2`), each with a required swatch of the style. The style registry holds a `look`: lit or unlit shading,
  roughness, metallic factor, an optional ink outline and the swatches that glow (`emissive`), all plain material fields, so GLB, FBX, the stage and the axonometric drawing agree.
  The graphic views (dark-line, dark-solid, light-line, light-solid) of `modelOf` and `modelOfAsset` build the styled body, coloured by the swatch of every solid (light and dark by theme);
  thermal, forces and moments are measured and always build the realistic scenes. Poses and clips are the asset's: the styled solids hang on its bones. The axonometric depiction draws the
  same body with the swatch fills, the bands of a lit style, the outline of the look, and the ink and paper of the style. A scale the rendition does not model is refused by name
  (`model-style-scale-unavailable`) and a style without its styling by `model-style-missing`; nothing is substituted. The files of a style carry its id in their name.

  THE REFERENCE is python-jsonschema, which judges the schema variants and shares no code with ajv, and an own sRGB transfer function over the fixture style and rendition; the subject answers with the owned model builder and writers, three's colour management and `GLTFLoader`, the Khronos glTF validator, MuPDF for the rasterised axonometric drawing and ajv.

  @id-styled-body
  @level-quick
  @mode-differential
  Scenario: The styled body is painted by swatch with the look
    Given the sample figure, the fixture rendition and a lit style with an outline
    When the light-solid model is built in that style
    Then every solid has exactly the light colour of its swatch, the roughness and the metallic factor of the look, the dark views use the dark colour and the line views are unlit paper

  @id-edges-flat
  @level-quick
  @mode-differential
  Scenario: A style without outline is flat and shows no edge in the solid views
    Given an unlit style without outline
    When the model is built
    Then the solid views have no edge, the line views have ink edges and every material is unlit

  @id-emissive
  @level-quick
  @mode-differential
  Scenario: Emissive swatches glow
    Given a style whose cloth swatch is emissive
    When the model is built
    Then the cloth solids have the swatch colour as emissive colour and all other solids none

  @id-scenes-poses
  @level-quick
  @mode-differential
  Scenario: One document holds the styled body, the realistic analytic scenes and the poses of the asset
    Given the model of the whole asset in a style, and a styled and a realistic model with every pose and the walk clip
    When the scenes, nodes, poses, animations and the written model JSON are read
    Then the body scene holds the styled solids, the thermal and structure scenes are realistic, the measured views equal the realistic ones, poses and clips are the asset's and every styled solid rides on a bone

  @id-refusals
  @level-quick
  @mode-differential
  Scenario: A request the style cannot answer is refused by name
    Given a style, a styling and a scale
    When the model is requested
    Then it is refused with `model-style-missing`, `model-style-mismatch`, `model-style-scale-unavailable` or `model-scale-unknown` in English and German

  @id-file-names
  @level-quick
  @mode-differential
  Scenario: The files of a style are named after it
    Given a style other than realistic
    When the names of GLB, model JSON, FBX and ZIP are formed
    Then the style is the last word before the extension and the realistic names are unchanged

  @id-glb-materials
  @level-quick
  @mode-differential
  Scenario: A styled GLB is read by three and accepted by the Khronos validator
    Given a GLB of a style with an emissive swatch and one of an unlit style
    When three parses them and the validator judges them
    Then the colours, metallic factors and emissive factors are those of the look and the unlit extension is used

  @id-outline-shell
  @level-quick
  @mode-differential
  Scenario: The outline is a hull shell and ink feature edges
    Given a styled body with an outline
    When the model, the shell geometry and the GLB are made
    Then every solid has a hull shell offset by the outline width at the scale, in the ink of every view, wound inward on the same joints

  @id-cli-batch
  @level-quick
  @mode-differential
  Scenario: The command line and the batch take the style
    Given `--style` on glb, fbx, model and model-zip and a catalog with one styled asset
    When the arguments are parsed and the batch runs
    Then the style is required, a measured FBX view is refused, the batch writes into the folder of the style and skips an asset without a styled body

  @id-axonometric
  @level-quick
  @mode-differential
  Scenario: The axonometric drawing is the style's
    Given the axonometric depiction of the styled state
    When its fills, edges and raster are read
    Then a lit style is banded, an unlit style flat in the swatch colours, the outline has the width of the look and the ink of the style, and MuPDF paints the swatch colours

  @id-styled-roles
  @level-quick
  @mode-differential
  Scenario: The pens of the style, not the realistic ones, draw the styled body
    Given a styled body with a role that the realistic scale, or the style itself, has no pen for
    When the axonometric depiction of the styled state is drawn from four cameras
    Then every solid is filled, the realistic pens change no outline and a role without a style pen only lacks its outline

  @id-schema-verdicts
  @level-quick
  @mode-differential
  Scenario: The schema of the styled body is judged alike by two validators
    Given the fixture rendition and broken variants
    When ajv and python-jsonschema judge them
    Then both accept the fixture and refuse a solid without swatch, a thermal list, missing volumes, an unknown scale key and an unknown solid kind
