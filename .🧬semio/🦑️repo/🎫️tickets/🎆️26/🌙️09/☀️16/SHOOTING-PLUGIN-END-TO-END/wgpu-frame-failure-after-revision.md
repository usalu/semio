# Frame failure after GLB revision correction

In the recorded run, both base GLB requests completed and the normal scene mesh was published. Frame preparation completed successfully for generation 19. Generation 21 included the `patchShots` action and also logged successful preparation immediately before `original-frame-failure: original native failure retained`. The trace has no `frame copy unit` diagnostic or underlying native failure detail.

The revision correction affects exact shared GLB requests made by both icon export and the icon SVG preview. The normal world-scene GLB request uses a separate authority path, and the change does not directly alter raster producer binding or frame retirement. The SVG preview consumes the decoded mesh's geometry and retains the original mesh owner, so the changed nonzero revision travels with that owner even though SVG construction does not use it as its scene revision. This makes an interaction with preview ownership possible, but the available log does not establish one.

The generic failure text is hard-coded by the frame worker when it receives a retained native failure object. Its text does not identify the original refusal. Capturing or decoding that retained failure, or comparing an independently successful retry, is necessary before assigning a root cause.
