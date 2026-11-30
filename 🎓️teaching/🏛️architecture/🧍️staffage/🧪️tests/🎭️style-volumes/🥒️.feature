@capability-staffage-style-volumes
Feature: A style has its own handcrafted 3D body
  A rendition (`🗂️catalog/<category>/<asset>/🎭️styles/<style>/🔣️.json`) holds `volumes`, keyed exactly like its `representations`: the 3D body of each scale, a list of solids on the
  bones of the asset (every kernel solid kind and validator of `semio.staffage/v2`), each with a required swatch of the style. The style registry holds a `look`: lit or unlit shading,
  roughness, metallic factor, an optional ink outline and the swatches that glow (`emissive`), all plain material fields, so GLB, FBX, the stage and the axonometric drawing agree.
  The graphic views (dark-line, dark-solid, light-line, light-solid) of `modelOf` and `modelOfAsset` build the styled body, coloured by the swatch of every solid (light and dark by theme);
  thermal, forces and moments are measured and always build the realistic scenes. Poses and clips are the asset's: the styled solids hang on its bones. The axonometric depiction draws the
  same body with the swatch fills, the bands of a lit style, the outline of the look, and the ink and paper of the style. A scale the rendition does not model is refused by name
  (`model-style-scale-unavailable`) and a style without its styling by `model-style-missing`; nothing is substituted. The files of a style carry its id in their name.

  THE REFERENCES are three (sRGB to linear, `GLTFLoader`), the Khronos glTF validator, MuPDF for the rasterised axonometric drawing, and ajv and python-jsonschema for the schema.

  Scenario: The styled body is painted by swatch with the look
    Given the sample figure, the fixture rendition and a lit style with an outline
    When the light-solid model is built in that style
    Then every solid has exactly the light colour of its swatch, the roughness and the metallic factor of the look, and the dark views use the dark colour

  Scenario: Line views and edges follow the style
    Given the same model
    When the line views and the edge materials are read
    Then the line views are unlit paper of the style under ink edges, and a style without outline shows no edge in the solid views

  Scenario: Emissive swatches glow
    Given a style whose cloth swatch is emissive
    When the model is built
    Then the cloth solids have the swatch colour as emissive colour and all other solids none

  Scenario: Measured views stay realistic
    Given the thermal, forces and moments views
    When they are built in a style
    Then the document equals the realistic one

  Scenario: Poses and clips are the asset's
    Given a styled and a realistic model with every pose and the walk clip
    When their nodes, poses and animations are compared
    Then they are equal and every styled solid rides on a bone

  Scenario Outline: A request the style cannot answer is refused by name
    Given a style, a styling and a scale
    When the model is requested
    Then it is refused with `model-style-missing`, `model-style-mismatch`, `model-style-scale-unavailable` or `model-scale-unknown` in English and German

  Scenario: One document holds the styled body and the realistic analytic scenes
    Given the model of the whole asset in a style
    When its scenes are listed
    Then the body scene holds the styled solids and the thermal and structure scenes the realistic ones, over the scales the rendition models

  Scenario: The files of a style are named after it
    Given a style other than realistic
    When the names of GLB, model JSON, FBX and ZIP are formed
    Then the style is the last word before the extension and the realistic names are unchanged

  Scenario: A styled GLB is read by three and accepted by the Khronos validator
    Given a GLB of a style with an emissive swatch and one of an unlit style
    When three parses them and the validator judges them
    Then the colours, metallic factors and emissive factors are those of the look and the unlit extension is used

  Scenario: The command line and the batch take the style
    Given `--style` on glb, fbx, model and model-zip and a catalog with one styled asset
    When the arguments are parsed and the batch runs
    Then the style is required, a measured FBX view is refused, the batch writes into the folder of the style and skips an asset without a styled body

  Scenario: The axonometric drawing is the style's
    Given the axonometric depiction of the styled state
    When its fills, edges and raster are read
    Then a lit style is banded, an unlit style flat in the swatch colours, the outline has the width of the look and the ink of the style, and MuPDF paints the swatch colours

  Scenario: The schema of the styled body is judged alike by two validators
    Given the fixture rendition and broken variants
    When ajv and python-jsonschema judge them
    Then both accept the fixture and refuse a solid without swatch, a thermal list, missing volumes, an unknown scale key and an unknown solid kind
