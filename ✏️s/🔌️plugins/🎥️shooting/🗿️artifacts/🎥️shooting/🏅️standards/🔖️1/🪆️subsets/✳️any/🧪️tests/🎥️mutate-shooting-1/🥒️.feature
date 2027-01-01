@capability-shooting-1-mutate
@oracle-shooting-1-python-independent
@comparison-ordered-json-v1
@mutations-shooting-1-any
Feature: Apply every typed SHOOTING mutation to the vocabulary's own committed render scene and against an independent Python implementation
  `s.shooting.shooting` is a semio-NATIVE artifact — the `shooting.shooting.dsl` grammar, with its typed
  table columns and its `deg`-suffixed angle literals, is defined by this repository alone. This case
  carries a recorded no-oracle decision (`shooting-render-scene-mutation-semantics`, in
  `../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json`) whose third-party survey is
  argued rather than assumed: glTF 2.0, USD and Collada are named, and declined on the one structural
  point that matters here — none of them models a SHOT, and eleven of the thirty-one kinds address
  one. That decision is narrowed to an empty `capabilities` list rather than deleted (it already was,
  by a prior shard of this same ticket), because its own investigation remains the honest record of
  what was checked; a dated note is appended recording that the `asset://` blocker it named is now
  resolved.

  🐍️ `🐍️component.py` beside this file is the second IMPLEMENTATION that decision named as the
  remaining debt: all thirty-one kinds of this vocabulary, written in Python from this subset's own
  committed `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json` document shape and each
  kind's own committed `(mutation, after)` leaf fixture, and from
  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-DIRECT-LEAF-OVERHAUL/📓️taxonomy.md`'s
  verb table. It imports nothing from the Rust it judges and transliterates none of it. Both
  implementations now read the SAME committed bytes: every kind's own `(mutation, after)` path is a
  declared `asset://` fixture (added to the ONE shared before-document this feature already declared),
  rather than being carried only inline in the `params` column, so the plan pins its digest and a
  Python reference can resolve it. Separately, `identity-round-trip` remains refused for the reason
  this decision already states: this subset's committed snapshot text grammar is the repository-wide
  placeholder `payload = OCTET+`, whose header production declares `"schema" SP "stdio.json"` against
  an artifact whose own first line says otherwise.

  📄️ The base document is real, committed, and is not this case's invention in any part. All thirty-one
  of this vocabulary's per-kind leaf fixtures under
  `../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/<kind>/` commit the SAME
  before-snapshot, byte for byte — SHA-1 `6441b72754e5c649b2b07a2f2b244313467f85a0`, verified across all
  thirty-one copies — and this case reads that one document where the domain already keeps it, at
  `shared://🧬️mutations/✏️rename-asset/🏷️renames/📸️snapshot/⬅️before/🔣️.json`.
  It carries two assets (one with a quaternion orientation and a non-unit scale, one with neither), two
  saved cameras, two shots (one with a background and a camera reference, one with neither), a full scene
  lighting block and both active-selection ids. Every `params` cell below is likewise the committed
  payload of that kind's OWN leaf fixture, transcribed verbatim and not reworded — this is the one subset
  in this wave whose committed fixtures pin POSITIVE branches rather than guards, because
  `ShootingSnapshot` holds its assets, shots, cameras and scene INLINE and mints no content-addressed
  child handle, so its leaf authors could state a real `➡️after` by hand. All thirty-one were checked
  against the shared before-state and every one of them moves it. The `dir`/`fixture` columns name the
  SAME leaf, now also declared as `asset://` fixtures so the Python reference can resolve them.

  🎞️ The `identity-round-trip` scenario reads a different real committed file on purpose: the plugin's
  own DSL example at
  `asset://🎬️demo/🗣️.dsl.semio`.
  That is where the TEXT codec's evidence has to come from — the before-snapshot above is committed as
  JSON and would prove nothing about the handcrafted block/table grammar. The example carries only one
  asset and no saved camera at all, which is exactly why it cannot serve as the mutation base: six kinds
  address the saved-camera collection and would have nothing to address.

  🧬️ The vocabulary is `ShootingMutation`'s thirty-one variants in declaration order and its shape is
  this subset's own. Three id-keyed ORDERED collections each take the per-collection recipe — `assets`
  gets create/delete/rename/change-url/reorder plus three BATCH spatial verbs (`drag`, `rotate`, `scale`
  each carry an `assetIds` list, because a viewport gesture moves a selection and not a record),
  `shots` gets create/delete/rename/reorder plus one verb per independently editable render field
  (width, height, format, shape) and a camera replacement, `saved-cameras` gets
  create/delete/rename/reorder plus a view replacement — then two active-selection verbs, then one verb
  per scene lighting scalar. There is no `no-mutation` and no `set-snapshot`: whole-document replacement
  is not expressible as an in-history mutation in this generation of the taxonomy and goes through
  `ArtifactStore::reset`. Note the spelling: every `ShootingMutation` payload renames its fields to
  camelCase (`newName`, `assetIds`, `toIndex`), the same casing as the variant tag — exactly as each
  committed leaf fixture and leaf payload schema is. Every `create-<singular>` kind's `index` field
  is descriptive of authoring intent only — apply is append-only, confirmed against production's own
  docstring on `CreateAsset`/`CreateShot`/`CreateSavedCamera` — which is why every committed `delete-*`
  vector removes the TRAILING member: an append-only re-creation can only land back on the original
  position when that position was last.

  ⚖️ The projection is `(schema, assets, savedCameras, scene, shots, activeShotId, activeAssetId)`. The
  composed `emblem` child handle is deliberately NOT projected: it is a content address for an
  `stdio.semio.image` child, no kind of this vocabulary addresses it, and the committed base document
  does not carry one.

  @id-mutate
  @level-exhaustive
  @mode-differential
  Scenario Outline: Apply <id> to the committed render scene and observe it move
    Given the committed before-snapshot every leaf fixture of this vocabulary shares shared://🧬️mutations/✏️rename-asset/🏷️renames/📸️snapshot/⬅️before/🔣️.json
    And the committed mutation payload shared://🧬️mutations/<dir>/<fixture>/🦠️mutation/🔣️.json
    And the committed after-document shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/➡️after/🔣️.json
    When the <id> mutation is applied through apply_shooting_mutation
      """
      {"kind": "<id>", "params": <params>}
      """
    Then the resulting projection differs from the base projection, and the two implementations agree
    Examples:
      | id                              | params                                                                                                                                                                            | dir                               | fixture                               |
      | create-asset                    | {"mutation":"createAsset","asset":{"id":"asset-detail","name":"Detail","url":"/mesh/detail.glb","format":"glb","origin":[0.0,4.0,0.0],"orientation":null,"scale":null},"index":0} | ➕️create-asset                    | ➕️appends                  |
      | delete-asset                    | {"mutation":"deleteAsset","id":"asset-prop"}                                                                                                                                      | 🗑️delete-asset                    | 🗑️removes           |
      | rename-asset                    | {"mutation":"renameAsset","id":"asset-hero","newName":"Lead"}                                                                                                                    | ✏️rename-asset                    | 🏷️renames            |
      | change-asset-url                | {"mutation":"changeAssetUrl","id":"asset-prop","newUrl":"/mesh/prop-v2.glb"}                                                                                                     | 🌐️change-asset-url                | 🌐️points          |
      | reorder-assets                  | {"mutation":"reorderAssets","id":"asset-hero","toIndex":1}                                                                                                                       | 🔀️reorder-assets                  | 🔀️moves    |
      | drag-assets                     | {"mutation":"dragAssets","assetIds":["asset-hero","asset-prop","asset-ghost"],"dx":4.0,"dy":-1.0,"dz":0.5}                                                                       | ↔️drag-assets                     | 🚚️offsets |
      | rotate-assets                   | {"mutation":"rotateAssets","assetIds":["asset-hero"],"ax":0.0,"ay":0.0,"az":1.0,"angle":1.5}                                                                                     | 🔄️rotate-assets                   | 🔄️spins              |
      | scale-assets                    | {"mutation":"scaleAssets","assetIds":["asset-hero"],"sx":2.0,"sy":2.0,"sz":2.0}                                                                                                  | ↕️scale-assets                    | 📏️doubles              |
      | create-shot                     | {"mutation":"createShot","shot":{"id":"shot-macro","label":"Macro","width":128,"height":128,"format":"png","shape":"rectangle"},"index":null}                                     | 📸️create-shot                     | 📸️appends                    |
      | delete-shot                     | {"mutation":"deleteShot","id":"shot-close"}                                                                                                                                       | 🚮️delete-shot                     | 🚫️removes           |
      | rename-shot                     | {"mutation":"renameShot","id":"shot-close","newLabel":"Detail"}                                                                                                                  | 🏷️rename-shot                     | 🔤️relabels         |
      | change-shot-width               | {"mutation":"changeShotWidth","id":"shot-close","newWidth":1024}                                                                                                                 | 📏️change-shot-width               | ↔️widens             |
      | change-shot-height              | {"mutation":"changeShotHeight","id":"shot-close","newHeight":768}                                                                                                                | 📐️change-shot-height              | ↕️heightens           |
      | change-shot-format              | {"mutation":"changeShotFormat","id":"shot-wide","newFormat":"svg"}                                                                                                               | 🖼️change-shot-format              | 🎨️switches             |
      | change-shot-shape               | {"mutation":"changeShotShape","id":"shot-wide","newShape":"ellipse"}                                                                                                             | ✂️change-shot-shape               | ⭕️rounds           |
      | reorder-shots                   | {"mutation":"reorderShots","id":"shot-close","toIndex":0}                                                                                                                        | 🔃️reorder-shots                   | ⬆️moves             |
      | replace-shot-camera             | {"mutation":"replaceShotCamera","shotId":"shot-wide","newCamera":{"position":[3.0,-3.0,2.0],"target":[0.0,0.0,0.5],"zoom":1.5,"fov":40.0}}                                      | 📷️replace-shot-camera             | 📷️rewrites   |
      | create-saved-camera             | {"mutation":"createSavedCamera","savedCamera":{"id":"cam-top","label":"Top","camera":{"position":[0.0,0.0,20.0],"target":[0.0,0.0,0.0],"zoom":1.0,"fov":50.0}},"index":null}     | 🎥️create-saved-camera             | 🎥️appends              |
      | delete-saved-camera             | {"mutation":"deleteSavedCamera","id":"cam-close"}                                                                                                                                 | 🧹️delete-saved-camera             | 🚫️removes            |
      | rename-saved-camera             | {"mutation":"renameSavedCamera","id":"cam-close","newLabel":"Tight"}                                                                                                             | 🪪️rename-saved-camera             | 🔤️relabels           |
      | replace-saved-camera-view       | {"mutation":"replaceSavedCameraView","id":"cam-close","newCamera":{"position":[1.0,-1.0,0.75],"target":[0.0,0.0,1.0],"zoom":4.0,"fov":20.0}}                                     | 🎞️replace-saved-camera-view       | 📍️repositions            |
      | reorder-saved-cameras           | {"mutation":"reorderSavedCameras","id":"cam-close","toIndex":0}                                                                                                                  | 🔁️reorder-saved-cameras           | 🔁️moves              |
      | set-active-shot                 | {"mutation":"setActiveShot","shotId":"shot-close"}                                                                                                                               | 🎯️set-active-shot                 | 🎯️activates                  |
      | set-active-asset                | {"mutation":"setActiveAsset","assetId":"asset-prop"}                                                                                                                             | 📌️set-active-asset                | 📌️activates                  |
      | change-scene-sun-enabled        | {"mutation":"changeSceneSunEnabled","newEnabled":false}                                                                                                                          | ☀️change-scene-sun-enabled        | ☀️switches                |
      | change-scene-sun-azimuth        | {"mutation":"changeSceneSunAzimuth","newAzimuth":315.0}                                                                                                                          | 🧭️change-scene-sun-azimuth        | 🧭️turns        |
      | change-scene-sun-elevation      | {"mutation":"changeSceneSunElevation","newElevation":60.0}                                                                                                                       | 🌅️change-scene-sun-elevation      | 🌅️raises        |
      | change-scene-sun-intensity      | {"mutation":"changeSceneSunIntensity","newIntensity":1.2}                                                                                                                        | 💡️change-scene-sun-intensity      | 💡️dims                |
      | change-scene-ambient-intensity  | {"mutation":"changeSceneAmbientIntensity","newIntensity":0.25}                                                                                                                   | 🔅️change-scene-ambient-intensity  | 🔅️dims         |
      | change-scene-shadow-enabled     | {"mutation":"changeSceneShadowEnabled","newEnabled":false}                                                                                                                       | 🌑️change-scene-shadow-enabled     | 🌑️switches            |
      | change-scene-shadow-opacity | {"mutation":"changeSceneShadowOpacity","newOpacity":0.6} | 🌒️change-scene-shadow-opacity | 🌒️sets |
      | change-scene-shadow-softness | {"mutation":"changeSceneShadowSoftness","newSoftness":0.6} | 🌘️change-scene-shadow-softness | 🌘️sets |
      | change-scene-material-roughness | {"mutation":"changeSceneMaterialRoughness","newRoughness":0.25}                                                                                                                  | 🪨️change-scene-material-roughness | ✨️polishes       |
      | set-shot-drawing | {"mutation":"setShotDrawing","id":"shot-close","patch":{"fillColor":{"value":"#A5F"},"hiddenLines":true,"outlineLines":true,"outlineColor":"#0b7","outlineWidth":3,"visibleWidth":2.5,"creaseAngle":45,"intersectionLines":false,"fillStyle":"tones","fillTones":5,"layerMappings":[{"source":"Walls","target":"Structure","color":"#123456","width":0.5,"fillColor":"#abc","visible":true},{"source":"Roof","visible":false}]}} | ✒️set-shot-drawing | 🖌️assigns |
      | patch-shot-camera | {"mutation":"patchShotCamera","shotId":"shot-close","field":"zoom","camera":{"position":[2.0,-2.0,1.5],"target":[0.0,0.0,1.0],"zoom":2.5,"fov":35.0},"fallback":{"position":[2.0,-2.0,1.5],"target":[0.0,0.0,1.0],"zoom":2.0,"fov":35.0}} | 🎛️patch-shot-camera | 📐️frames |
      | set-shot-auto-fit | {"mutation":"setShotAutoFit","id":"shot-close","autoFit":false} | 🎯️set-shot-auto-fit | 📐️sets |
      | set-shot-sheet | {"mutation":"setShotSheet","id":"shot-close","resolution":300.0,"scale":50.0} | 📄️set-shot-sheet | 📄️sizes |
      | set-shot-section | {"mutation":"setShotSection","id":"shot-close","section":{"origin":[0.0,0.0,1.0],"normal":[0.0,0.0,1.0],"hatch":"lines","fill":"#333333"}} | 🔪️set-shot-section | 🔪️cuts |
      | set-shot-sources | {"mutation":"setShotSources","id":"shot-close","sources":[{"assetId":"asset-prop","opacity":0.375,"role":"cutter"},{"assetId":"asset-hero"}]} | 🧩️set-shot-sources | 🧩️selects |

  @id-inverse
  @level-exhaustive
  @mode-differential
  Scenario Outline: Undoing <id> restores the committed render scene exactly
    Given the committed before-snapshot every leaf fixture of this vocabulary shares shared://🧬️mutations/✏️rename-asset/🏷️renames/📸️snapshot/⬅️before/🔣️.json
    And the committed mutation payload shared://🧬️mutations/<dir>/<fixture>/🦠️mutation/🔣️.json
    And the committed after-document shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/➡️after/🔣️.json
    When the <id> mutation is applied through apply_shooting_mutation
      """
      {"kind": "<id>", "params": <params>}
      """
    And every step of its own computed inverse is applied through apply_shooting_mutation
    Then the projection equals the base projection again, and the two implementations agree
    Examples:
      | id                              | params                                                                                                                                                                            | dir                               | fixture                               |
      | create-asset                    | {"mutation":"createAsset","asset":{"id":"asset-detail","name":"Detail","url":"/mesh/detail.glb","format":"glb","origin":[0.0,4.0,0.0],"orientation":null,"scale":null},"index":0} | ➕️create-asset                    | ➕️appends                  |
      | delete-asset                    | {"mutation":"deleteAsset","id":"asset-prop"}                                                                                                                                      | 🗑️delete-asset                    | 🗑️removes           |
      | rename-asset                    | {"mutation":"renameAsset","id":"asset-hero","newName":"Lead"}                                                                                                                    | ✏️rename-asset                    | 🏷️renames            |
      | change-asset-url                | {"mutation":"changeAssetUrl","id":"asset-prop","newUrl":"/mesh/prop-v2.glb"}                                                                                                     | 🌐️change-asset-url                | 🌐️points          |
      | reorder-assets                  | {"mutation":"reorderAssets","id":"asset-hero","toIndex":1}                                                                                                                       | 🔀️reorder-assets                  | 🔀️moves    |
      | drag-assets                     | {"mutation":"dragAssets","assetIds":["asset-hero","asset-prop","asset-ghost"],"dx":4.0,"dy":-1.0,"dz":0.5}                                                                       | ↔️drag-assets                     | 🚚️offsets |
      | rotate-assets                   | {"mutation":"rotateAssets","assetIds":["asset-hero"],"ax":0.0,"ay":0.0,"az":1.0,"angle":1.5}                                                                                     | 🔄️rotate-assets                   | 🔄️spins              |
      | scale-assets                    | {"mutation":"scaleAssets","assetIds":["asset-hero"],"sx":2.0,"sy":2.0,"sz":2.0}                                                                                                  | ↕️scale-assets                    | 📏️doubles              |
      | create-shot                     | {"mutation":"createShot","shot":{"id":"shot-macro","label":"Macro","width":128,"height":128,"format":"png","shape":"rectangle"},"index":null}                                     | 📸️create-shot                     | 📸️appends                    |
      | delete-shot                     | {"mutation":"deleteShot","id":"shot-close"}                                                                                                                                       | 🚮️delete-shot                     | 🚫️removes           |
      | rename-shot                     | {"mutation":"renameShot","id":"shot-close","newLabel":"Detail"}                                                                                                                  | 🏷️rename-shot                     | 🔤️relabels         |
      | change-shot-width               | {"mutation":"changeShotWidth","id":"shot-close","newWidth":1024}                                                                                                                 | 📏️change-shot-width               | ↔️widens             |
      | change-shot-height              | {"mutation":"changeShotHeight","id":"shot-close","newHeight":768}                                                                                                                | 📐️change-shot-height              | ↕️heightens           |
      | change-shot-format              | {"mutation":"changeShotFormat","id":"shot-wide","newFormat":"svg"}                                                                                                               | 🖼️change-shot-format              | 🎨️switches             |
      | change-shot-shape               | {"mutation":"changeShotShape","id":"shot-wide","newShape":"ellipse"}                                                                                                             | ✂️change-shot-shape               | ⭕️rounds           |
      | reorder-shots                   | {"mutation":"reorderShots","id":"shot-close","toIndex":0}                                                                                                                        | 🔃️reorder-shots                   | ⬆️moves             |
      | replace-shot-camera             | {"mutation":"replaceShotCamera","shotId":"shot-wide","newCamera":{"position":[3.0,-3.0,2.0],"target":[0.0,0.0,0.5],"zoom":1.5,"fov":40.0}}                                      | 📷️replace-shot-camera             | 📷️rewrites   |
      | create-saved-camera             | {"mutation":"createSavedCamera","savedCamera":{"id":"cam-top","label":"Top","camera":{"position":[0.0,0.0,20.0],"target":[0.0,0.0,0.0],"zoom":1.0,"fov":50.0}},"index":null}     | 🎥️create-saved-camera             | 🎥️appends              |
      | delete-saved-camera             | {"mutation":"deleteSavedCamera","id":"cam-close"}                                                                                                                                 | 🧹️delete-saved-camera             | 🚫️removes            |
      | rename-saved-camera             | {"mutation":"renameSavedCamera","id":"cam-close","newLabel":"Tight"}                                                                                                             | 🪪️rename-saved-camera             | 🔤️relabels           |
      | replace-saved-camera-view       | {"mutation":"replaceSavedCameraView","id":"cam-close","newCamera":{"position":[1.0,-1.0,0.75],"target":[0.0,0.0,1.0],"zoom":4.0,"fov":20.0}}                                     | 🎞️replace-saved-camera-view       | 📍️repositions            |
      | reorder-saved-cameras           | {"mutation":"reorderSavedCameras","id":"cam-close","toIndex":0}                                                                                                                  | 🔁️reorder-saved-cameras           | 🔁️moves              |
      | set-active-shot                 | {"mutation":"setActiveShot","shotId":"shot-close"}                                                                                                                               | 🎯️set-active-shot                 | 🎯️activates                  |
      | set-active-asset                | {"mutation":"setActiveAsset","assetId":"asset-prop"}                                                                                                                             | 📌️set-active-asset                | 📌️activates                  |
      | change-scene-sun-enabled        | {"mutation":"changeSceneSunEnabled","newEnabled":false}                                                                                                                          | ☀️change-scene-sun-enabled        | ☀️switches                |
      | change-scene-sun-azimuth        | {"mutation":"changeSceneSunAzimuth","newAzimuth":315.0}                                                                                                                          | 🧭️change-scene-sun-azimuth        | 🧭️turns        |
      | change-scene-sun-elevation      | {"mutation":"changeSceneSunElevation","newElevation":60.0}                                                                                                                       | 🌅️change-scene-sun-elevation      | 🌅️raises        |
      | change-scene-sun-intensity      | {"mutation":"changeSceneSunIntensity","newIntensity":1.2}                                                                                                                        | 💡️change-scene-sun-intensity      | 💡️dims                |
      | change-scene-ambient-intensity  | {"mutation":"changeSceneAmbientIntensity","newIntensity":0.25}                                                                                                                   | 🔅️change-scene-ambient-intensity  | 🔅️dims         |
      | change-scene-shadow-enabled     | {"mutation":"changeSceneShadowEnabled","newEnabled":false}                                                                                                                       | 🌑️change-scene-shadow-enabled     | 🌑️switches            |
      | change-scene-shadow-opacity | {"mutation":"changeSceneShadowOpacity","newOpacity":0.6} | 🌒️change-scene-shadow-opacity | 🌒️sets |
      | change-scene-shadow-softness | {"mutation":"changeSceneShadowSoftness","newSoftness":0.6} | 🌘️change-scene-shadow-softness | 🌘️sets |
      | change-scene-material-roughness | {"mutation":"changeSceneMaterialRoughness","newRoughness":0.25}                                                                                                                  | 🪨️change-scene-material-roughness | ✨️polishes       |
      | set-shot-drawing | {"mutation":"setShotDrawing","id":"shot-close","patch":{"fillColor":{"value":"#A5F"},"hiddenLines":true,"outlineLines":true,"outlineColor":"#0b7","outlineWidth":3,"visibleWidth":2.5,"creaseAngle":45,"intersectionLines":false,"fillStyle":"tones","fillTones":5,"layerMappings":[{"source":"Walls","target":"Structure","color":"#123456","width":0.5,"fillColor":"#abc","visible":true},{"source":"Roof","visible":false}]}} | ✒️set-shot-drawing | 🖌️assigns |
      | patch-shot-camera | {"mutation":"patchShotCamera","shotId":"shot-close","field":"zoom","camera":{"position":[2.0,-2.0,1.5],"target":[0.0,0.0,1.0],"zoom":2.5,"fov":35.0},"fallback":{"position":[2.0,-2.0,1.5],"target":[0.0,0.0,1.0],"zoom":2.0,"fov":35.0}} | 🎛️patch-shot-camera | 📐️frames |
      | set-shot-auto-fit | {"mutation":"setShotAutoFit","id":"shot-close","autoFit":false} | 🎯️set-shot-auto-fit | 📐️sets |
      | set-shot-sheet | {"mutation":"setShotSheet","id":"shot-close","resolution":300.0,"scale":50.0} | 📄️set-shot-sheet | 📄️sizes |
      | set-shot-section | {"mutation":"setShotSection","id":"shot-close","section":{"origin":[0.0,0.0,1.0],"normal":[0.0,0.0,1.0],"hatch":"lines","fill":"#333333"}} | 🔪️set-shot-section | 🔪️cuts |
      | set-shot-sources | {"mutation":"setShotSources","id":"shot-close","sources":[{"assetId":"asset-prop","opacity":0.375,"role":"cutter"},{"assetId":"asset-hero"}]} | 🧩️set-shot-sources | 🧩️selects |

  @id-identity-round-trip
  @level-long
  @mode-round-trip
  Scenario: Decode and re-encode the real committed shooting DSL artifact
    Given the plugin's own committed DSL artifact asset://🎬️demo/🗣️.dsl.semio
    When it is parsed with parse_dsl and printed back with print_dsl
    Then the printed bytes are identical to the committed bytes and reparsing preserves the projection
      """
      {"kind": "identity-round-trip", "params": {"carrier": "byte-exact"}}
      """
