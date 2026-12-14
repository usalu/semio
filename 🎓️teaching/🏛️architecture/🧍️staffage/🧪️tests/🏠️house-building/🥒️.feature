@capability-staffage-houses
@oracle-python-jsonschema-staffage-houses
@comparison-ordered-json-v1
Feature: A single-family house has a building block and an architectural drawing set
  The category `houses` has an asset block `building` (site, storeys, cantilevers, pipes, features, the roof court) and every authored representation carries `drawings`: a floor plan
  per storey, a roof plan, a longitudinal and a cross section and four elevations at 1:50, 1:100 and 1:200, a site plan and four elevations at 1:500. `building` is forbidden in every
  other category. The semantic validator reports the codes building-forbidden, house-building-required, house-tag-missing, house-storeys, house-storey-unknown, house-cantilever-span,
  house-roof-flat, house-court, house-feature-unknown, house-terrain-solid-unknown, house-drawings, drawing-section-plane-outside, drawing-section-angle, drawing-storey-unknown and drawing-facing-invalid
  with a path and an English and German message.

  THE REFERENCE is python-jsonschema, a JSON Schema validator that shares no code with ajv or with the owned validator. It applies the patches of the vectors of
  `🧫️fixtures/🏠️house-building/🔣️.json` with its own code and judges the resulting documents against `semio.staffage/v2`; the TypeScript subject answers with ajv and the owned
  validator, so the two schema validators must agree on every vector and the owned validator must report exactly the codes the vector states.

  @id-vector-verdicts
  @level-quick
  @mode-differential
  Scenario: A vector is judged alike by every validator
    Given the sample figure turned into a complete house with the patch of every vector applied
    When python-jsonschema, or ajv and the owned validator, judge each document
    Then both schema validators give the verdict of the vector and the owned validator reports exactly its house codes

  @id-code-vocabulary
  @level-quick
  @mode-differential
  Scenario: Every house code is exercised by a vector
    Given the vectors of the house fixture
    When the codes of all vectors are united and compared with the codes of the owned house validator
    Then they are the same fifteen codes

  @id-schema-structure
  @level-quick
  @mode-differential
  Scenario: The new objects are closed and optional on the existing ones
    Given the schema definitions Building, BuildingSite, Storey, Cantilever, BuildingPipe, Court and ArchitecturalDrawing
    When their additional properties and the required members of Asset and AuthoredRepresentation are read
    Then every new object forbids additional properties and neither building nor drawings is required

  @id-roof-fall
  @level-quick
  @mode-differential
  Scenario: The fall of a roof is the tangent of the tilt of its transform
    Given a unit box roof solid, flat and rotated about the horizontal axis by the angle whose tangent is one tenth
    When the fall of the roof is measured
    Then the flat roof falls by zero and the rotated roof by one tenth

  @id-category-contract
  @level-quick
  @mode-differential
  Scenario: The category is part of the contract
    Given the schema twin and the manifest
    When the categories are read
    Then houses is the last category in both and its folder exists with the manifest title in English and German
