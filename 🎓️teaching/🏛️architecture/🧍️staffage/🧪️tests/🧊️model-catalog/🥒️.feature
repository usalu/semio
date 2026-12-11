@capability-staffage-model-catalog
@oracle-khronos-gltf-validator-staffage-models
@comparison-ordered-json-v1
Feature: Every asset of the catalog has a valid 3D model set
  The catalog-wide guard covers all 152 assets. For each asset it checks the authored volume and the 3D formats offered in `exports`, the procedural model (valid, tessellated without
  non-finite or degenerate triangles, watertight where the solid kind is closed), the extent of the solids in the presentation pose, without the contact surfaces of role `ground` (the wall a figure leans against, left out as in the 2D dimension rule), against `dimensions` (the authoring gate of
  `volume-drafting`: 8 % per axis, at least 15 mm; where the presentation pose misses, the best-matching named pose is reported and the rest pose is never compared), the triangle budget
  per preset scale, and the files of the batch export read back from disk. A limitation is stated per asset with its reason; nothing else is excused.

  THE REFERENCES are the Khronos gltf-validator, three's GLTFLoader and FBXLoader, assimp (assimpjs), Ajv with the semio.model/v1 schema, fflate, an independent weld-and-count of edges
  for watertightness and the physical dimensions of the asset.

  The subject names the checks it claims; the oracle runs every one against the files with the references.

  @id-guard-finds-every-asset
  @level-quick
  @mode-differential
  Scenario: The guard finds every asset
    Given the catalog
    When the asset folders are listed
    Then every asset is found once and there are at least 152

  @id-four-scales-per-asset
  @level-quick
  @mode-differential
  Scenario: Every asset ships the four digital scales
    Given every selected asset
    When its authored scales are read
    Then body, thermal and structural models exist at 1:50, 1:100, 1:200 and 1:500

  @id-asset-model-sets
  @level-quick
  @mode-differential
  Scenario: Each asset offers and validates its models
    Given an asset and its batch export
    When the volume, the exports, the geometry, every pose GLB with seven variants, every clip FBX loaded by three and assimp, the model JSON with Ajv, the ZIP and the extent against `dimensions` (without contact surfaces of role `ground`) are audited
    Then no check reports a finding that is not a stated limitation
