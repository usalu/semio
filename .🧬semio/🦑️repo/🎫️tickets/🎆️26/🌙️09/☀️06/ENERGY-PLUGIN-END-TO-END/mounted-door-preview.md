# Mounted door scene preview

The existing scene now borrows doors from both the numerical Model and retained EnergyModelView, renders them through the existing polygon mesh and interaction instance owners, and uses the existing 5 mm lift after exact authored geometry. Windows precede doors in per-host bay order, matching the mounted exporter; host bay counts also drive window shade bounds. Door polygons contribute to camera bounds and their IDs, host, dimensions and rings to fit revision. The editor Visible wrapper filters doors by hidden host zone and maps selected door IDs to that zone.

Native unit tests were added for mixed parametric window and door bays, exact authored door lift, selection instance, fit revision and bounds, retained-row rendering, and hidden-zone selection. They have not been compiled or run: the existing Cargo build remains queued and no additional native admission was started.

Independent Three.js oracle over the neutral fixture passed (run 20261231T175911970Z-95949-xz8vh6): host normal, lift, polygon areas and triangulations, and bay centers. It validates fixture geometry, not execution of Rust or a browser. Tree-sitter parsed nine modified Rust files (run 20261231T180159138Z-3196-5ayd1e); syntax parsing is not type checking. Strict repo limits on scene, snapshot and editor model closures returned zero over-limit findings and 24 near-limit findings (72 files, 4 manifests, 5 compile units); existing editor configuration fixture paths account for the near path findings.

The retained/synchronous scene builds are not proof of paid, bounded preview custody. Geometry validation and host cutouts remain outside this change. Native and browser verification remain necessary.

## Typed selection and read-only inspection

Door instances and outline rows now use canonical target `d<decimal id>` (for example `d50`), distinct from a window's numeric `50`. The interaction domain declares the door granularity; each door scene instance explicitly carries `interactionGranularityId: door` as required by World3dHost's per-instance selection contract. The outline nests virtualized door rows after windows; the inspector shows localized, unit-aware read-only fields. Hidden-zone filtering maintains a separate door-ID set, and selected typed door targets map to their host zone. No door mutation controls were added.

The neutral fixture records equal numeric window/door IDs and canonical/invalid typed targets. Three.js geometry plus independent JavaScript target decoder passed in run 20261231T181005214Z-40025-j0bsko. Tree-sitter parsed 15 modified Rust sources in run 20261231T181005214Z-40026-y3ca94; strict limits over scene, interaction and panels reported zero over and two near limits. Native scene, retained snapshot, interaction, visibility, outline and inspector tests were authored but have not run while the existing Cargo request is queued. Physical browser selection and inspector rendering remain unverified. These checks do not demonstrate compilation or user-facing picking.

The general mutable catalogue still has no door family; the read-only inspector handles typed door selection explicitly. Any future command must parse this target through the typed interaction helper, and must preserve family identity when IDs collide.
