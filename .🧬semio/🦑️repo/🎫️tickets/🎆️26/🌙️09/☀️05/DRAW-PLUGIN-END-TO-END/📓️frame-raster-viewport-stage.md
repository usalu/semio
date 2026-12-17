# Frame Raster Viewport Metadata Stage

Archive: `🗑️generated/wgpu-mounted-frame-viewport-metadata-dec13.zip`. Lineage: `wgpu-mounted-frame-cut-metadata-dec13.zip`, based on `wgpu-mounted-canvas-empty-raster-scissor-dec13.zip`. It does not include the separate raster viewport candidate.

GpuContext captures physical width and height, exact logical projection width and height, and device scale bits. The host captures this with the group cut and the frame job binds the pair to the transaction, cursor, both draw lists and nested retained frame freshness. The old frame polling entry point supplies None. The GPU validates the physical group cut and both draw lists against the current exact viewport before uploads, begin-present and each advance. A missing viewport preserves old-caller behavior.

Resize writes logical dimensions before the physical-size early return; a logical-only change invalidates both retained candidate equality and GPU viewport comparison. Physical or scale changes are also detected. An invalid physical or logical dimension, or invalid scale, cannot produce viewport metadata.

Validation: archive structural checks passed for capture, defaults, old caller, nested freshness, all three GPU gates, and resize order. No compilation or runtime test was run. No third-party or language-agnostic oracle was added. Merging with the separate candidate must preserve its edits in shared GPU execution files.

Changed staged paths relative to the empty-raster-scissor pack:

- `tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs`
- `tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧠️gpu-context-and-meshes/🦀️.rs`
- `tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧷️prepared-upload-and-present-steps/🦀️.rs`
- `tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/📋️draw-list-and-retained-output/🦀️.rs`
- `tree/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧠️app-runtime/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧵️frame-job/🦀️.rs`
- `tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs`

## Content Addressed Archive

Archive: `wgpu-frame-raster-viewport-authenticated-dec13.zip`

SHA-256: `d300bd74be2e3ba52f35b7eb1a5a8082696f69308f0db8cc40de3264d9e9ff39`

Parent: `wgpu-mounted-canvas-empty-raster-scissor-dec13.zip` SHA-256 `5a107254c5240a855ad6ea29a1064707cdef5cf88da47804618a1467f3b45780`. All 234 output hashes were recalculated from archived bytes and independently verified after writing.

Changed from parent:

- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🖥️frame-into-step-and-frame/🦀️.rs` — `2c13f6abd2a341018b63c710b504824cf567ec1356bbc495693c36c18633423d`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧠️gpu-context-and-meshes/🦀️.rs` — `10691283f1eb32044bb7cc8de83cabb9ae234db65713fc5d75fee4946678baee`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧷️prepared-upload-and-present-steps/🦀️.rs` — `c99b7edd0f9483e51ab16adfa2bc8c906b18ac4eba73e0db2e6703502c20b44e`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/📋️draw-list-and-retained-output/🦀️.rs` — `fa5638031ef8215a8ced5edf1fbed081ac466bbc67a412babe6f3127e9f1f470`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🏷️types/🦀️.rs` — `ce2aa328bd13cd9390059e43bd96d2823cf8ddf4b3d827124f940206d11484f8`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧠️app-runtime/🦀️.rs` — `5f6f34c5d3fc3b67ebfc9da799699d85d738edd258abec88786ff7c16e997cce`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🦀️.rs` — `d2f146580f03c41cf47a0cdff6a16af154969f6ff393857814454e0416dfabca`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs` — `2e4009e5a067f44634a9663f06338d3ae5269dc2df94bacddf2b70a7e6b446ca`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧵️frame-job/🦀️.rs` — `c8503378f4389a8bb9765c0943c96c8fa4bd83927cd410b9cfbfbea11d97f745`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs` — `67cd86f7d9d18e08dcad267320a76eb521a141eaa1af6a2277700a5f3129276c`

## Pre-Raster Freshness Gate

Archive: `wgpu-frame-viewport-before-raster-dec13.zip` SHA-256 `2c76efdb86d21fb430ef119dbf20ace0d38179da5423f80bd614ba05903d381e`. Parent: `wgpu-frame-raster-viewport-authenticated-dec13.zip` SHA-256 `d300bd74be2e3ba52f35b7eb1a5a8082696f69308f0db8cc40de3264d9e9ff39`. All output hashes were recalculated and verified.

Presenter revalidates the packet before each BeginGpu, Ownership, Engine, Uploads and Stage step; a stale viewport aborts the candidate through the existing retirement path. GPU upload, begin-present and each advance still revalidate independently, including after the packet transfers into the presentation gate. Cleanup proceeds through Aborted. The implementation is structurally checked, not compiled or runtime tested.

Changed from parent:

- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧷️prepared-upload-and-present-steps/🦀️.rs` — `c9f03842c855b199fa4e327dcf7388f417942a15af2bd96c49425ba1cf8a5f3a`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🖥️frame-presentation/🎬️present-step-inner/🦀️.rs` — `dca23f290c1d8494e2b8a030a5ec6c41a716b8a34e8dbff8e7d53737206cf457`
