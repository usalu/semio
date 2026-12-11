@capability-staffage-volume
@oracle-shapely-jsonschema-staffage-volume
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: The declarative 3D volume of an asset is a schema contract with semantic rules
  `asset.volumes` (`🧬️schema/🔣️.json`, `semio.staffage/v2`, one `body`, `thermal` and `structure` list per scale) lists solids bound to the bones of the rig, in the bone-local rest frame in metres: box, ellipsoid, capsule,
  revolve, extrude, loft and indexed polyhedron, each with a material, a role, a tone, optional weights over bones, a transform and a repeat; thermal solids name a region and layer, structural solids a member and a part, either may be an `{ of }` reference.
  The schema judges the shape; the owned validator judges the meaning with one stable rule id per rule: the bone, the material and the regions exist, weights name bones and
  sum to 1, sizes and radii are positive, an extrusion runs from a smaller to a larger coordinate, profiles are simple polygons with their holes strictly inside and apart,
  a polyhedron is a connected, outward-facing closed triangular shell without crossing faces, a loft has two sections, a repeat count is between 1 and 256, `of` references resolve and solid ids are unique per list.

  THE REFERENCES are python-jsonschema for the schema (the subject answers with ajv), shapely for the validity of every profile and for every segment intersection (the subject also holds the owned verdicts to the exact predicates of robust-predicates), and the
  hand-computed bounding box of the sample figure from the rest frames of its rig, which the oracle reads from the raw bytes of the subject run.

  @id-schema-contract
  @level-quick
  @mode-differential
  Scenario: The schema restates the constants and the shape of the twin
    Given the definitions named by the fixture and the enums and limits of the TypeScript twin
    When the schema is read
    Then every definition exists, the enums and limits equal the constants of the twin and every solid kind requires the common fields

  @id-figure-conforms
  @level-quick
  @mode-differential
  Scenario: The sample figure's volume conforms
    Given the hand-authored volume of the sample figure
    When ajv validates the asset and the owned validator checks the volume
    Then both accept it and its bounding box equals the dimensions of the figure within the extent tolerance

  @id-rule-variants
  @level-quick
  @mode-differential
  Scenario: Each rule has a broken variant that only it rejects
    Given the sample figure with one defect per rule, such as a missing bone, weights that sum to 0.8, a profile that crosses itself or a repeat of 257
    When the owned validator checks the volume
    Then it reports exactly the rule that the defect breaks, with a path and a message in English and German

  @id-schema-rejects
  @level-quick
  @mode-differential
  Scenario: The schema alone rejects what has no shape
    Given the sample figure with an unknown solid kind, a missing tone or a profile of two points
    When ajv validates it
    Then it is invalid

  @id-profiles
  @level-quick
  @mode-differential
  Scenario: Third-party geometry judges the profiles
    Given polygons with holes and open profiles, valid and broken
    When shapely checks their validity and robust-predicates their segment intersections
    Then the owned verdicts are identical

  @id-axonometric
  @level-quick
  @mode-differential
  Scenario: The axonometric viewpoint is depicted, never refused
    Given the axonometric viewpoint that the schema declares
    When a depiction or the export command asks for it
    Then the 3D volume is drawn: see the scenarios of the axonometric depiction
