# Process viewer imported mesh preview

The read-only viewer replayed all stock through the solid kernel, which rejects imported GLB meshes. The editor already displays these meshes directly. The viewer now decodes and displays imported mesh stock with its stored position and normalized axis-angle rotation, while keeping solid replay and empty-subtraction behavior.

The language-neutral fixture contains the shared mesh-engine single-triangle GLB and a translated, rotated stock pose. The Rust regression compares the projected positions and pose against the fixture. The accompanying third-party check independently reads the GLB with glTF Transform and computes the rotation with Three.js; it passed via `repo tools exec --light node`.

The targeted `repo test-rust` timed out after 300 seconds without completion. Native Cargo was refused by the repository compiler ingress; it must run via the repository launcher. Capacity friction was reported as blocker g1-m03-415.

`cargo metadata --locked --no-deps` succeeded via the registered light tool. The existing viewer lock entry already includes `semio-framework`, previously a dev dependency. Full locked resolution through the gated launcher was cancelled after waiting for capacity.
