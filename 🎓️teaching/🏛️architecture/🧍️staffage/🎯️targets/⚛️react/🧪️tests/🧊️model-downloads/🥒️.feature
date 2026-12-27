Feature: 3D downloads
  Scenario: GLB per pose
    Given the sample figure with the exports glb, fbx and model
    When the GLB of the pose stand is exported
    Then it validates with the Khronos glTF validator with no errors and no warnings, three's GLTFLoader loads it, and it holds the seven views as material variants
    And its thermal scenes carry the air flow on individually numbered stream and vapour nodes, with numbered fog nodes when fog is present, and no node is named for an emitter
    And it is named asset_pose_model_all_1-100.glb and is the same bytes for the same request
  Scenario: FBX per clip
    When the FBX of the clip walk is exported in the thermal representation
    Then three's FBXLoader loads it with the clip's animation and it is named asset_clip_model_thermal_1-100.fbx
  Scenario: Animated asset interval and sampling
    Given an asset with an authored animation clip
    When the clip is exported as animated GLB and FBX over a selected interval at a selected sample rate
    Then independent Three.js loaders read both animations with the selected duration and interpolated boundary positions
    And the GLB validates without errors and the filenames distinguish customized timing
    And the detailed controls initially show the authored clip duration and sample rate
  Scenario: Curved geometry quality
    Given an asset with curved procedural solids
    When the asset is exported in authored and fine quality as GLB and FBX
    Then independent readers load both qualities and the fine quality contains more curved-surface triangles
    And authored quality is the default and explicitly authored solid segments remain unchanged
  Scenario: Model JSON and ZIP
    When the model JSON of a pose and of a clip and the bundle are exported
    Then the documents validate against the kernel, and the ZIP holds a GLB and a JSON per pose and an FBX and a JSON per clip, read back by an independent unzip
  Scenario: Progress and cancellation
    Then progress runs from 0 to 100 percent, a signal aborted before or during the work returns cancelled, and an asset without volume is refused in English and German
  Scenario: The export panel
    Then it offers the 3D formats the asset's exports name (the bundle with the model), marks a missing volume, lets the pose, the clip or either be chosen, runs with progress and cancel and blocks drawings under the 3D model viewpoint

  Scenario: Quick SVG runs before CAD availability is known
    Given the asset's export panel is probing DWG support
    When the current drawing is quick-exported
    Then the SVG download starts with default format options without waiting for the probe
