# WGPU mailbox scene-state dependency

The managed WGPU build reported two unresolved `semio_renderer_wgpu_scene_state` references from the runtime mailbox's asset-step and pending-work code. Both functions are defined by scene-state's pending-raster owner and publicly reexported by its facade. The runtime mailbox manifest now declares that existing first-party path dependency, and its root Cargo lock entry includes the same package once.

Locked offline Cargo metadata with `--no-deps` succeeded. Independent TOML checks confirmed the path's package identity, the single lock edge, and the facade reexport. This metadata check does not compile or resolve the full dependency graph; the managed WGPU retry remains the compiler verification.
