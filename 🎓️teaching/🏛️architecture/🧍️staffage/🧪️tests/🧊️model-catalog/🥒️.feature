@capability-staffage-model-catalog
@oracle-khronos-gltf-validator-staffage-models
@comparison-ordered-json-v1
Feature: Every asset of the catalog has a valid 3D model set
  The catalog-wide guard covers every asset; the sweep that audits each asset runs in the cases `model-catalog-shard-1` to `-N`; every asset is a unit of work with an estimated time (clips, frames times bones, poses; coefficients in the fixture `model-catalog-budget`, the plan of the catalog in `model-catalog-plan`), an asset estimated above the target of a shard is split into disjoint groups of clips and poses plus one unit that makes the complete file set and checks its one ZIP against the files, and the units are packed into as few shards as keep each at the target, the unsettled assets in the last ones. For each asset it checks the authored volume and the 3D formats offered in `exports`, the procedural model (valid, tessellated without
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

  @id-check-cli-reports-the-model-budget
  @level-quick
  @mode-differential
  Scenario: The catalog check reports the model budget the guard enforces
    Given an asset of the catalog
    When the check measures the triangles of every scene and the GLB size of every pose
    Then they equal those of the audit and of the exported files, the budget is the guard's 400 000 triangles at the finest scale of a mode and 8 MB per pose GLB, and an asset above it is reported with keyed English and German messages

  @id-four-scales-per-asset
  @level-quick
  @mode-differential
  Scenario: Every asset ships the four digital scales
    Given every selected asset
    When its authored scales are read
    Then body, thermal and structural models exist at 1:50, 1:100, 1:200 and 1:500

  @id-shards-cover-every-asset-once
  @level-quick
  @mode-differential
  Scenario: The shards cover every asset, clip and pose exactly once
    Given the plan of the catalog and the coefficients of the estimate
    When the assets are cut into units and the units are packed into shards
    Then the plan equals the real assets, every asset, clip and pose is in exactly one unit, every split asset has its zip unit, a wrong or missing ZIP member is found, the streamed ZIP equals the in-memory ZIP, a unit that does not fit the free disk is refused before it starts, a machine fault is told from a finding, a clip document evaluated at every original frame misses a changed key and a wrong time, assimp in a child process gives the facts of assimp in this process, only the work directories of dead processes are cleared, the estimate of a unit is never below the measured export of an asset and keeps the sparsely keyed vacuum-cleaner inside the sandbox, every unit is in exactly one shard, the shard folders are exactly the files of the shared definition, no shard exceeds the target unless it holds one unit alone, and the unsettled assets are in the last shards
