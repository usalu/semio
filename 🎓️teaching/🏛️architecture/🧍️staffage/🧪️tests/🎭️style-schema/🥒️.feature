@capability-staffage-styles
@oracle-python-jsonschema-staffage-styles
@comparison-ordered-json-v1
Feature: Styles are a schema-first dimension of the archive
  Realistic is the asset itself; every other style is a rendition file, a handcrafted re-drawing of one asset on its own rig, drawn with the pens, hatches, palette,
  ink, paper and paint of the style registry (`🗂️catalog/🎭️styles/<style>/🔣️.json`). `🧬️schema/🎭️style/🔣️.json` (draft-07, `$id` semio.staffage-style/v1) is the
  normative contract; shapes, pens, hatches, texts and slugs are the definitions of `semio.staffage/v2`. A shape of a rendition carries a swatch of the palette of its
  style, a shape of an asset never does; the manifest row of an asset lists realistic and every style that has a rendition file. The semantic validator reports the codes
  style-unknown, style-asset-mismatch, style-bone-unknown, style-swatch-unknown, style-swatch-forbidden, style-hatch-unknown, style-envelope, style-view-empty,
  style-range-invalid, manifest-styles-mismatch, style-volumes-mismatch, style-material-unknown and style-volume-empty with a path and an English and German message.
  A rendition also holds `volumes`, keyed like its representations: the handcrafted 3D body of each scale (`StyleVolume`), a list of solids of the asset's rig (every kernel solid
  kind and validator of `semio.staffage/v2`) each with a required swatch; a style holds a `look`, the 3D counterpart of its paint (shading, roughness, metallic, outline and
  the emissive swatches), made of material fields only.

  THE REFERENCE is python-jsonschema, a JSON Schema validator that shares no code with ajv or with the owned validator: it must accept every style document, every rendition file and the fixtures, and
  it must judge every vector of `🧫️fixtures/🎭️style-schema/🔣️.json` as it states; the owned validator must report exactly the codes of the vector.

  @id-schema-contract
  @level-quick
  @mode-differential
  Scenario: The style schema restates the twin and keeps every object closed
    Given the style schema, the main schema and the style constants of the TypeScript twin
    When the draft, the id, the style ids, the shape and solid kinds, the swatch members and the required members are read
    Then both agree, every object forbids additional properties and the fixtures conform

  @id-vector-verdicts
  @level-quick
  @mode-differential
  Scenario: A vector is judged alike by every validator
    Given a base document with the patch of the vector applied and every style document of the catalog
    When python-jsonschema, or ajv and the owned validator, judge each document
    Then both schema validators give the verdict of the vector and the owned validator reports exactly its codes

  @id-catalog-documents
  @level-long
  @mode-differential
  Scenario: Every style document and rendition file of the catalog conforms
    Given the style registry and the rendition files under the asset folders
    When they are validated against the schema and against the asset they draw
    Then there is no issue and realistic is the asset itself

  @id-manifest-styles
  @level-quick
  @mode-differential
  Scenario: The manifest lists the styles that exist
    Given the manifest and the rendition files on disk
    When the styles of every row are compared with the files
    Then every row lists realistic and exactly the styles that have a rendition file

  @id-loader-envelope
  @level-quick
  @mode-differential
  Scenario: The envelope is a relative deviation and the loader finds what is on disk
    Given a realistic bounding box and a styled one, and a catalog folder with one style and one rendition
    When the largest relative deviation of an edge is measured and the registry, the rendition and the styles of an asset are read
    Then the deviation is that edge divided by the realistic extent of its axis, the missing rendition is null and the asset is offered in realistic and the style

  @id-complete-matrix
  @level-quick
  @mode-differential
  Scenario: Every catalog asset has every style at every scale
    Given every manifest asset and its five rendition files
    When their drawings and volumes are checked at 1:50, 1:100, 1:200 and 1:500
    Then the manifest offers all six styles and all four scales and each cell has three authored views and a nonempty 3D body
