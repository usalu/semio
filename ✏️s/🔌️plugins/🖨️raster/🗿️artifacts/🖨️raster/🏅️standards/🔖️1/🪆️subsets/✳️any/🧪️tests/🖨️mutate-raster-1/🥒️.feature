@capability-raster-1-mutate
@oracle-raster-python-independent
@comparison-ordered-json-v1
@mutations-raster-1-any
Feature: Apply every typed raster-document mutation twice — once in Rust, once in Python — and require the same answer

  The subject applies Raster mutations in Rust. An independent Python reference checks the
  layer tree and asset pool; pixel operations use a small owned image and compare RGBA samples.
  Each inverse scenario also checks restoration of the original document. The remove-asset
  rows start with a materialized wordmark so the inverse can recover its decoded image.

  The artifact is real. `shared://🖨️mutate-raster-1/🔣️.snapshot.json` was derived ONCE by
  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️23/END-TO-END-TESTING-REFACTOR/w16-cross-language/🐍️derive-raster-board.py`,
  and every node in it is copied from a committed file. The document's `schema`, `id` and `title`,
  its 1024×1024 `backdrop` pixel layer bound to the `semio-emblem` image key, its `brighten`
  `brightnessContrast` adjustment layer with its committed 0.12/0.08 parameters, and the real
  `semio-emblem` asset handle all come from the artifact's own committed demo carrier
  (`🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio`, whose members are
  hex-of-UTF-8 in a compact positional encoding). The `artwork` GROUP with its `sketch` child is
  taken verbatim from the committed `create-layer` vector's before-document. The derivation is that
  composition and nothing else; no field is edited.

  It exists because the committed carrier is FLAT and three of the layer kinds address a group:
  `create-layer` takes a `parentId`, `delete-layer`'s committed vector removes a group with nested
  children, and `reorder-layers` can lift a node OUT of a group. It also closes a gap this case's own
  feature already named: `add-layer-asset` and `remove-layer-asset` had NO accepting committed
  vector — the two that exist are a declared warned no-op and a declared rejection — and the
  real-document rows below exercise both in their accepting direction for the first time.

  The committed specification vectors were KEPT, not replaced. `spec-vector-<kind>` replays each
  handcrafted triple through both implementations, and its `verdict` column states which of the three
  answers that vector commits to: `applied` must reach the committed after-document and move it,
  `noop` must reach it without moving it (`add-layer-asset` re-attaching an asset already on the
  document, whose committed outcome is `status: "applied"` with a `mutation.no-op` warning), and
  `refused` must be refused with the document left alone (`remove-layer-asset` naming an asset the
  document never attached, whose committed outcome is `status: "rejected"`,
  `code: "mutation.target-missing"`).

  Why the Python reference does not read the carrier. The committed `.dsl.semio` example is a compact
  positional tuple encoding with no prose document, and only ONE example of it exists — one pixel
  layer and one adjustment layer, with no group node at all, so the encoding of a group's `children`
  cannot be read off it. It is read once by the derivation script above, whose reading is checked by
  the fields it produces, and the carrier's own laws stay asserted in role on the Rust side.

  @id-mutate
  @level-long
  @mode-differential
  Scenario Outline: Apply <id> to the real derived Semio demo board
    Given the real derived board shared://🖨️mutate-raster-1/🔣️.snapshot.json
    And the small unbound canvas shared://🧬️mutations/🖌️paint-stroke/🖌️paints/📸️snapshot/⬅️before/🔣️.json
    And the owned wordmark image shared://🖨️mutate-raster-1/🎞️.wordmark.json
    When the <id> mutation is applied with the parameters the feature states
      """
      <mutation>
      """
    Then both implementations produce the same document
    Examples:
      | id                           | mutation                                                                                                                                                                                                                                                                                    |
      | create-layer                 | {"mutation":"createLayer","parentId":"artwork","index":0,"layer":{"kind":"pixel","id":"ink","name":"Ink","visible":true,"opacity":1.0,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0},"mask":null,"width":1024,"height":1024,"imageKey":null,"locked":false}}    |
      | delete-layer                 | {"mutation":"deleteLayer","layerId":"artwork"}                                                                                                                                                                                                                                              |
      | ungroup-layer                | {"mutation":"ungroupLayer","layerId":"artwork"} |
      | reorder-layers               | {"mutation":"reorderLayers","layerId":"sketch","parentId":null,"index":0}                                                                                                                                                                                                                   |
      | rename-layer                 | {"mutation":"renameLayer","layerId":"backdrop","newName":"Emblem Backdrop"}                                                                                                                                                                                                                 |
      | change-layer-visible         | {"mutation":"changeLayerVisible","layerId":"brighten","newVisible":false}                                                                                                                                                                                                                   |
      | change-layer-opacity         | {"mutation":"changeLayerOpacity","layerId":"backdrop","newOpacity":0.375}                                                                                                                                                                                                                   |
      | change-layer-blend-mode      | {"mutation":"changeLayerBlendMode","layerId":"brighten","newBlendMode":"screen"}                                                                                                                                                                                                            |
      | move-layer                   | {"mutation":"moveLayer","layerId":"backdrop","newX":-128.5,"newY":64.25}                                                                                                                                                                                                                    |
      | resize-layer                 | {"mutation":"resizeLayer","layerId":"backdrop","newWidth":2048,"newHeight":1024}                                                                                                                                                                                                            |
      | change-layer-pixels | {"mutation":"changeLayerPixels","layerId":"backdrop","expectedImageKey":"semio-emblem","content":{"imageKey":"semio-emblem","width":2048,"height":512},"transform":null} |
      | change-layer-adjustment-kind | {"mutation":"changeLayerAdjustmentKind","layerId":"brighten","newAdjustmentKind":"curves"}                                                                                                                                                                                                  |
      | add-layer-asset              | {"mutation":"addLayerAsset","assetId":"semio-wordmark","asset":{"schema":"stdio.semio.image","width":2,"height":1,"colorspace":"rgba","bitDepth":8,"frames":[{"delayMs":25,"rgba8":"FCg8/2R4jP8="}],"icc":"AQIDBA==","metadata":[{"key":"Title","value":"Überblick"},{"key":"Author","value":"Raster"}]}}                                                        |
      | remove-layer-asset           | {"mutation":"removeLayerAsset","assetId":"semio-wordmark"}                                                                                                                                                                                                                                    |

      | change-layer-locked | {"mutation":"changeLayerLocked","layerId":"sketch","expected":false,"locked":true} |
      | change-layer-adjustment-parameter | {"mutation":"changeLayerAdjustmentParameter","layerId":"brighten","parameter":"brightness","expected":0.12,"value":0.375} |
      | change-layer-mask | {"mutation":"changeLayerMask","layerId":"sketch","expected":null,"mask":{"enabled":true,"linked":true,"invert":false,"width":32,"height":16,"imageKey":null,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}} |
      | change-layer-transform | {"mutation":"changeLayerTransform","layerId":"artwork","expected":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"transform":{"x":-2,"y":4,"a":1,"b":0,"c":0.25,"d":1}} |
      | change-canvas | {"mutation":"changeCanvas","expected":{"x":-256,"y":-256,"width":512,"height":512},"canvas":{"x":-320,"y":-200,"width":640,"height":400}} |
      | change-guides | {"mutation":"changeGuides","expected":[],"guides":[{"axis":"horizontal","position":0},{"axis":"vertical","position":-128.5}]} |
      | change-layer-clipping | {"mutation":"changeLayerClipping","layerId":"brighten","clipping":true} |
      | change-layer-content | {"mutation":"changeLayerContent","layerId":"backdrop","expectedImageKey":"semio-emblem","content":{"kind":"text","text":"Semio","fontFamily":"libertinusSerif","size":48,"weight":400,"italic":false,"alignment":"left","color":"#000000ff","lineHeight":1.25},"pixels":{"imageKey":"semio-emblem","width":2048,"height":512},"transform":null} |
      | change-layer-style | {"mutation":"changeLayerStyle","layerId":"backdrop","style":{"dropShadow":{"color":"#000000","opacity":0.5,"offsetX":6,"offsetY":6,"blur":8}}} |
      | change-layer-alpha-locked | {"mutation":"changeLayerAlphaLocked","layerId":"backdrop","alphaLocked":true} |

      | paint-stroke | {"mutation":"paintStroke","layerId":"paint","target":"pixels","tool":"brush","brush":{"size":1,"hardness":1,"opacity":1,"color":[0,0,1,1],"pressureSize":false,"pressureOpacity":false},"points":[{"x":2.5,"y":2.5,"pressure":255}],"selection":null,"split":null} |
      | fill-region | {"mutation":"fillRegion","layerId":"paint","target":"pixels","seed":{"x":1,"y":0},"tolerance":0,"color":[0,0,1,1],"selection":null} |
      | erase-similar | {"mutation":"eraseSimilar","layerId":"paint","target":"pixels","seed":{"x":0,"y":0},"tolerance":0,"contiguous":true,"selection":null} |
      | apply-filter | {"mutation":"applyFilter","layerId":"paint","filter":"flipHorizontal","params":{},"selection":null} |
      | transform-image | {"mutation":"transformImage","layerId":"paint","operation":"rotateClockwise","x":0,"y":0,"width":0,"height":0,"bilinear":false} |
      | fill-selection | {"mutation":"fillSelection","layerId":"paint","target":"pixels","color":[0,0,1,1],"selection":[{"start":6,"length":3,"coverage":255}]} |
      | write-pixel-region | {"mutation":"writePixelRegion","layerId":"paint","target":"pixels","x":3,"y":1,"width":1,"height":1,"samples":"AAD//w==","runs":""} |

  @id-inverse
  @level-long
  @mode-differential
  Scenario Outline: Undo <id> on the real derived board and land back on it
    Given the real derived board shared://🖨️mutate-raster-1/🔣️.snapshot.json
    And the small unbound canvas shared://🧬️mutations/🖌️paint-stroke/🖌️paints/📸️snapshot/⬅️before/🔣️.json
    And the owned wordmark image shared://🖨️mutate-raster-1/🎞️.wordmark.json
    When the <id> mutation is applied and then its own computed inverse is applied
      """
      <mutation>
      """
    Then both implementations agree on the mutated document AND on the restored one, node for node and index for index
    Examples:
      | id                           | mutation                                                                                                                                                                                                                                                                                    |
      | create-layer                 | {"mutation":"createLayer","parentId":"artwork","index":0,"layer":{"kind":"pixel","id":"ink","name":"Ink","visible":true,"opacity":1.0,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0},"mask":null,"width":1024,"height":1024,"imageKey":null,"locked":false}}    |
      | delete-layer                 | {"mutation":"deleteLayer","layerId":"artwork"}                                                                                                                                                                                                                                              |
      | ungroup-layer                | {"mutation":"ungroupLayer","layerId":"artwork"} |
      | reorder-layers               | {"mutation":"reorderLayers","layerId":"sketch","parentId":null,"index":0}                                                                                                                                                                                                                   |
      | rename-layer                 | {"mutation":"renameLayer","layerId":"backdrop","newName":"Emblem Backdrop"}                                                                                                                                                                                                                 |
      | change-layer-visible         | {"mutation":"changeLayerVisible","layerId":"brighten","newVisible":false}                                                                                                                                                                                                                   |
      | change-layer-opacity         | {"mutation":"changeLayerOpacity","layerId":"backdrop","newOpacity":0.375}                                                                                                                                                                                                                   |
      | change-layer-blend-mode      | {"mutation":"changeLayerBlendMode","layerId":"brighten","newBlendMode":"screen"}                                                                                                                                                                                                            |
      | move-layer                   | {"mutation":"moveLayer","layerId":"backdrop","newX":-128.5,"newY":64.25}                                                                                                                                                                                                                    |
      | resize-layer                 | {"mutation":"resizeLayer","layerId":"backdrop","newWidth":2048,"newHeight":1024}                                                                                                                                                                                                            |
      | change-layer-pixels | {"mutation":"changeLayerPixels","layerId":"backdrop","expectedImageKey":"semio-emblem","content":{"imageKey":"semio-emblem","width":2048,"height":512},"transform":null} |
      | change-layer-adjustment-kind | {"mutation":"changeLayerAdjustmentKind","layerId":"brighten","newAdjustmentKind":"curves"}                                                                                                                                                                                                  |
      | add-layer-asset              | {"mutation":"addLayerAsset","assetId":"semio-wordmark","asset":{"schema":"stdio.semio.image","width":2,"height":1,"colorspace":"rgba","bitDepth":8,"frames":[{"delayMs":25,"rgba8":"FCg8/2R4jP8="}],"icc":"AQIDBA==","metadata":[{"key":"Title","value":"Überblick"},{"key":"Author","value":"Raster"}]}}                                                        |
      | remove-layer-asset           | {"mutation":"removeLayerAsset","assetId":"semio-wordmark"}                                                                                                                                                                                                                                    |

      | change-layer-locked | {"mutation":"changeLayerLocked","layerId":"sketch","expected":false,"locked":true} |
      | change-layer-adjustment-parameter | {"mutation":"changeLayerAdjustmentParameter","layerId":"brighten","parameter":"brightness","expected":0.12,"value":0.375} |
      | change-layer-mask | {"mutation":"changeLayerMask","layerId":"sketch","expected":null,"mask":{"enabled":true,"linked":true,"invert":false,"width":32,"height":16,"imageKey":null,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}} |
      | change-layer-transform | {"mutation":"changeLayerTransform","layerId":"artwork","expected":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"transform":{"x":-2,"y":4,"a":1,"b":0,"c":0.25,"d":1}} |
      | change-canvas | {"mutation":"changeCanvas","expected":{"x":-256,"y":-256,"width":512,"height":512},"canvas":{"x":-320,"y":-200,"width":640,"height":400}} |
      | change-guides | {"mutation":"changeGuides","expected":[],"guides":[{"axis":"horizontal","position":0},{"axis":"vertical","position":-128.5}]} |
      | change-layer-clipping | {"mutation":"changeLayerClipping","layerId":"brighten","clipping":true} |
      | change-layer-content | {"mutation":"changeLayerContent","layerId":"backdrop","expectedImageKey":"semio-emblem","content":{"kind":"text","text":"Semio","fontFamily":"libertinusSerif","size":48,"weight":400,"italic":false,"alignment":"left","color":"#000000ff","lineHeight":1.25},"pixels":{"imageKey":"semio-emblem","width":2048,"height":512},"transform":null} |
      | change-layer-style | {"mutation":"changeLayerStyle","layerId":"backdrop","style":{"dropShadow":{"color":"#000000","opacity":0.5,"offsetX":6,"offsetY":6,"blur":8}}} |
      | change-layer-alpha-locked | {"mutation":"changeLayerAlphaLocked","layerId":"backdrop","alphaLocked":true} |
      | paint-stroke | {"mutation":"paintStroke","layerId":"paint","target":"pixels","tool":"brush","brush":{"size":1,"hardness":1,"opacity":1,"color":[0,0,1,1]},"points":[{"x":2.5,"y":2.5}],"selection":null,"split":null} |
      | fill-region | {"mutation":"fillRegion","layerId":"paint","target":"pixels","seed":{"x":1,"y":0},"tolerance":0,"color":[0,0,1,1],"selection":null} |
      | erase-similar | {"mutation":"eraseSimilar","layerId":"paint","target":"pixels","seed":{"x":0,"y":0},"tolerance":0,"contiguous":true,"selection":null} |
      | apply-filter | {"mutation":"applyFilter","layerId":"paint","filter":"flipHorizontal","params":{},"selection":null} |
      | transform-image | {"mutation":"transformImage","layerId":"paint","operation":"rotateClockwise","x":0,"y":0,"width":0,"height":0,"bilinear":false} |
      | fill-selection | {"mutation":"fillSelection","layerId":"paint","target":"pixels","color":[0,0,1,1],"selection":[{"start":6,"length":3,"coverage":255}]} |
      | write-pixel-region | {"mutation":"writePixelRegion","layerId":"paint","target":"pixels","x":3,"y":1,"width":1,"height":1,"samples":"AAD//w==","runs":""} |

  @id-spec-vector
  @level-exhaustive
  @mode-differential
  Scenario Outline: Replay the committed <id> specification vector through both implementations
    Given the committed before-document shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/⬅️before/🔣️.json
    And the committed mutation shared://🧬️mutations/<dir>/<fixture>/🦠️mutation/🔣️.json
    And the committed after-document shared://🧬️mutations/<dir>/<fixture>/📸️snapshot/➡️after/🔣️.json
    When the committed mutation is applied to the committed before-document
      """
      {"verdict": "<verdict>"}
      """
    Then each implementation gives the committed <verdict> answer in role, and the two agree
    Examples:
      | id                           | verdict | dir                             | fixture                     |
      | create-layer                 | applied | 🌱create-layer                   | 🖋️creates-an-ink-8a1bf9     |
      | delete-layer                 | applied | 🗑️delete-layer                   | 🚫️deletes  |
      | ungroup-layer                | applied | 📤️ungroup-layer                | 📤️releases |
      | reorder-layers               | applied | 🔀reorder-layers                 | ⤴️lifts   |
      | rename-layer                 | applied | ✏️rename-layer                   | ✏️renames  |
      | change-layer-visible         | applied | 👁️change-layer-visible           | 🙈️hides          |
      | change-layer-opacity         | applied | 🌫️change-layer-opacity           | 🌫️fades          |
      | change-layer-blend-mode      | applied | 🎨change-layer-blend-mode        | 💡️switches       |
      | move-layer                   | applied | ↔️move-layer                     | 📍️slides   |
      | resize-layer                 | applied | 📐resize-layer                   | 📐️resizes |
      | change-layer-pixels | applied | 🎨️change-layer-pixels | 🎨️preserves |
      | change-layer-adjustment-kind | applied | 🎚️change-layer-adjustment-kind   | 📈️switches  |
      | add-layer-asset              | noop    | 🖇️add-layer-asset                | 🖼️declines        |
      | remove-layer-asset           | refused | 🗂️remove-layer-asset             | 🖼️rejects   |
      | change-canvas | applied | 🖼️change-canvas | 🖼️resizes |
      | change-guides | applied | 📏️change-guides | 📏️replaces |
      | change-layer-clipping | applied | ✂️change-layer-clipping | ✂️clips |
      | change-layer-content | applied | 🔤️change-layer-content | 🧱️rasterizes |
      | change-layer-style | applied | 💄️change-layer-style | 🌑️casts |

  @id-identity-round-trip
  @level-long
  @mode-round-trip
  Scenario: Read the real derived board in both languages, and hold the committed carrier to its own laws in Rust
    Given the real derived board shared://🖨️mutate-raster-1/🔣️.snapshot.json
    And the artifact's own committed carrier asset://🎬️demo/🗣️.dsl.semio
    When each implementation reads the derived board, and the Rust additionally parses the committed carrier, prints it back and parses it again
      """
      {"mutation":"changeLayerVisible","layerId":"backdrop","newVisible":true}
      """
    Then both languages read the same document, and the Rust printing is an ArtifactDsl fixpoint
