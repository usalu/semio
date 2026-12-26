# Look at Construction Plane

The CAD View menu and Standard View command expose **Look at Construction Plane** in English and **Auf Konstruktionsebene blicken** in German. The same choice is available through the command palette and `mod+alt+shift+8`.

The command resolves the invoking window's active plane, projects the scene focus into it, and places an orthographic camera along the positive plane normal with plane Y up. It reuses the visible-object framing used by world-axis views. Empty scenes retain the prior orbit distance and project the current focus. Camera moves preserve the window's projection, and a standard world-axis view clears the custom camera up vector. The command publishes only the invoking window's preferences.

## Verification

- The language-neutral view-command fixture covers XY, XZ, YZ and a translated and rotated named plane. The Rust regression compares the calculated camera pose and serialized viewport camera. The editor dispatch regression checks that the command emits only the invoking window's configuration mutation.
- `construction-plane-oracle.ts` passed all four poses using Three.js matrix projection. It also checked the CAD record and viewport parsers for free orthographic projection and explicit camera up. The CAD parser accepted the default configuration without an up vector and rejected a malformed vector.
- The remote Rust route recognized both Cargo test files and found no eligible worker. The fleet recorded this as blocker `g1-m16-913`. The first local run was compiling dependencies when the MCP transport cancelled it at 300 seconds, tracked as `g1-m16-914`. Repo CLI run `20261226T140023527Z-2209-tla8r8` acquired a compiler lane after waiting on storage reservations, tracked as `g1-m16-915`. The coordinator prioritized the release-critical guest build, so the exact test was cancelled while waiting for host memory.

```sh
repo test-rust -- 'semio-s-artifact-cad-cad-commands::view::tests::construction_plane_views_preserve_distance_and_use_plane_coordinates'
```

The release needs a CAD guest build containing this change. The standalone parser and geometry checks exercised source contracts.
