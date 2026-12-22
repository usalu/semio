# WGPU runtime mailbox import audit

The WGPU production import audit covered 86 renderer crates from their manifest library roots and explicit Rust path modules. It compared direct internal imports with the owning manifests, including target-specific dependencies. The confirmed browser failure was the missing direct dependency from `semio-renderer-wgpu-runtime-mailbox` to `semio-renderer-wgpu-scene-state`. The runtime mailbox manifest and root lockfile both contain that edge in the current workspace. The audit found no additional confirmed direct `semio_*` import gap on the Wasm route.

The native frame pumps import `semio_renderer_wgpu_agent_elements` and `semio_framework_value` without declaring either crate. The references are in `🚰️shell-frame-pumps/🦀️.rs` at lines 63, 77, 86, and 114. The owning `🚰️shell-frame-pumps/📦️packages/🦀️rust/Cargo.toml` and the `semio-renderer-wgpu-shell-frame-pumps` stanza in `Cargo.lock` omit both direct dependency edges. Their enclosing functions are gated to `cfg(not(target_arch = "wasm32"))`. A native build needs both direct dependencies in the native target table and the corresponding lock edges.

This audit used source and lockfile inspection. Compilation was outside its scope.
