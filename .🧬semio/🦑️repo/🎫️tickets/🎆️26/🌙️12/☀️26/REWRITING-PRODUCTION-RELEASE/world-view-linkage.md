# World view linkage

The view-environment parser and renderer lifecycle provide option handling, WebGL context notifications, local image-based lighting and tone mapping. The camera clip-plane module supplies adaptive near clipping and camera projection ownership. The projection snap driver owns the camera through a morph and releases it on camera replacement or unmount.

The rigJson caller has no corresponding field in World3dScene, no schema and no producer found in current TypeScript sources. Its protocol cannot be reconstructed from the caller. The picture request specifies a PNG, dimensions, transparency and filename, but the existing hook receives only the environment and an instance-group ref, not the renderer, active camera or the curvilinear post-processing pipeline. A correct capture needs an explicit projection-aware scene capture port. Neither missing module was replaced with a no-op. Blocker: g1-m07-894.

The language-neutral clip fixture and Three.js projection/ownership checks are in the view-environment test folder. The focused repo test timed out after 300 seconds without a result (blocker g1-m07-895). The local typecheck likewise timed out after 300 seconds without a result.
