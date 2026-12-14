@capability-staffage-model-catalog
@oracle-khronos-gltf-validator-staffage-models
@comparison-ordered-json-v1
Feature: Every asset of shard 78 of the catalog has a valid 3D model set
  The units of shard 78, packed by estimated work from the plan of the catalog (assets, or groups of clips and poses of an asset too large for one shard), are audited exactly as in `model-catalog`; the shards together audit every asset, clip and pose once.

  THE REFERENCES are the Khronos gltf-validator, three's GLTFLoader and FBXLoader, assimp (assimpjs), Ajv with the semio.model/v1 schema, fflate, an independent weld-and-count of edges
  for watertightness and the physical dimensions of the asset.

  @id-asset-model-sets
  @level-long
  @mode-differential
  Scenario: Each asset offers and validates its models
    Given a unit of an asset and its batch export
    When the volume, the exports, the geometry, every pose GLB with seven variants, every clip FBX loaded by three and assimp, the model JSON with Ajv, the ZIP and the extent against `dimensions` (without contact surfaces of role `ground`) are audited
    Then no check reports a finding that is not a stated limitation
