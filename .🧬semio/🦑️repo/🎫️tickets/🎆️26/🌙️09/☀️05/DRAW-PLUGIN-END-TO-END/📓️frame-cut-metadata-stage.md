# Frame Physical Cut Metadata Stage

The staged archive carries the captured prepared group cut width, height, and exact scale bits into the frame transaction, cursor, both draw lists, and nested retained frame candidate. Retained freshness compares the cut. Existing construction defaults to None. The packet already receives the same cut and GPU presentation rejects changed physical cut. Logical projection extents are not authenticated by that cut; this metadata does not authorize logical-space culling.

This stage is not compiled or runtime tested. Archive structural assertions passed for the six changed files, default, propagation, and retained freshness. No language-agnostic or third-party oracle test has been added.

Changed staged paths:

- `tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs`
- `tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/📋️draw-list-and-retained-output/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧠️app-runtime/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧵️frame-job/🦀️.rs`
