@capability-staffage-model-scale-files
@oracle-gltf-transform-staffage-model-files
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: The file set of a four-scale asset passes every independent oracle
  A GLB per pose holds a glTF scene per authored scale and mode (the seven views as variants), an FBX per clip, scale and view is one scene, the model JSON holds the same kernel scenes, the ZIP equals the files.

  THE REFERENCES are the Khronos gltf-validator, three's GLTFLoader and FBXLoader, glTF-Transform, assimp, Ajv with the semio.model/v1 JSON Schema and fflate. The subject asserts the whole battery of the catalog guard on the exported file set; the oracle reads the GLB of the default pose, which the subject hands over as raw bytes, with glTF-Transform and counts scenes and triangles on its own.

  @id-geometry-valid
  @level-quick
  @mode-differential
  Scenario: The geometry of every scene is valid
    Given the handcrafted four-scale sample figure
    When the geometry of every scene is audited and the model document is read through Ajv with the kernel schema
    Then every scene is finite and watertight where its solid kind is closed and its triangles never grow towards coarser scales, and there is one scene per authored scale and mode in order

  @id-files-consistent
  @level-quick
  @mode-differential
  Scenario: The exported files are valid and consistent
    Given the whole file set exported
    When the files are audited and the GLB of the default pose is read back by glTF-Transform
    Then every GLB has the scenes in order and is read by three and glTF-Transform, every FBX loads in three and assimp and equals the triangles of its GLB scene (body and thermal), every model JSON validates with the same scenes, the body extent of every scale fits the dimensions and the ZIP equals its files
