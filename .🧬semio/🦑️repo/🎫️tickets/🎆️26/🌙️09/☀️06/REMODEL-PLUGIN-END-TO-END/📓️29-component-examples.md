# Component examples investigation

The production picker registry is `✏️editor/📚️examples/🦀️.rs`. Its three examples all point to the constant box mesh; only synthetic-orbit supplies real image content, injected by `set-active-example` into the durable artifact store. Relabeling or cloning these snapshots would give four misleading examples rather than the requested building components.

The local teaching staffage distribution includes GLB models for tilt windows and sliding doors. No matching prefabricated wooden wall or ribbed plate model was found by a filename search in the architecture teaching tree; no component photo sets were found in the Remodel example corpus. The GLB deserializer admits a real durable mesh through `GltfIntoRemodeling`, but consumes only its first primitive and drops scene graph and materials. The generated staffage distribution is not an established Remodel example provider and has not been validated for that lossy path.

To deliver these examples faithfully, provide or author four capture sets or appropriately licensed component geometry, populate each example with actual durable media or mesh, register localized labels and IDs, test the picker fixture and mesh/image content, and exercise each through the shipped selector and preview. The initial investigation therefore ruled out placeholder copies and unverified first-primitive imports; the authored previews below follow a different path.

## Authored previews

Four explicitly labeled authored schematic previews now use independently specified box solids: window, door, prefabricated timber wall frame, and ribbed plate. The selector loads their shared base document then seeds a distinct mesh through the same durable-content function as mesh import. They are schematic geometry, not photographs or reconstructed scans. The normal selector and browser preview have not yet been verified against a rebuilt component.

A Rust picker law checks that selection produces a resolvable durable mesh with the bounds in the language-neutral picker fixture. The test target could not start because the fleet cargo request was queued behind other work. A standalone Rust build of the actual solids passed a separate Three.js Box3 comparison against all four fixture bounds. This only validates geometry extents, not the picker or browser preview.

The seven example source, registry, command, dependency and test files were mirrored to `~/.rb/rc-bdc1` for the combined component build. Before mirroring, each existing release file differed from live only by the authored example hunks. No build was started by the example worker.
