# Pocket-cut roster and routed-path slice

The four contributed catalogs' component JSON embeds each machine catalog twice; the inventory below deduplicates machine/capability identity. All 14 listed entries use `pocketCut` with diameter and depth parameter IDs. Classification reflects the authored English descriptions, not an assertion that current replay implements these behaviors.

| Catalog | Machine / capability | Semantics |
| --- | --- | --- |
| Metal | pillarDrill / counterbore | Flat-bottomed cylindrical plunge. |
| Metal | millingMachine / pocketMill | End-mill round pocket or recess; needs a cutter trajectory when the pocket exceeds cutter diameter. |
| Metal | millingMachine / faceMill | Flat-face skimming; requires travel and a coverage region. |
| Metal | deburringMachine / holeDeburr | Countersinks a drilled rim; conical/chamfer geometry, not a flat cylinder. |
| Robotic | sixAxisMill / mill | Round end-mill pocket; cutter trajectory and robot pose. |
| Robotic | gantryCnc / mill | End-mill pocket; cutter trajectory. |
| Robotic | drillingRobot / countersink | Description explicitly says flat counterbore; cylindrical plunge despite its ID. |
| Robotic | finishingRobot / robotSand | Sanding patch; coverage, contact and material-removal semantics. |
| Concrete | demouldingRig / stripSlab | Lower props and remove soffit form; no machining subtraction implied. |
| Concrete | powerTrowel / troweling | Closes and burnishes surface; surface coverage, not an ordinary cylindrical subtraction. |
| Concrete | powerTrowel / exposeAggregate | Bush hammer/blast hardened surface; area coverage and removal. |
| Wood | drillPress / forstner | Flat-bottomed cylindrical plunge. |
| Wood | cncRouter / pocket | Round end-mill pocket; tool path and cleared region. |
| Wood | orbitalSander / sand | Thin surface removal with grain and grit; coverage. |

Source: `✏️s/🔌️plugins/🏭️process/🧩️extensions/{🔩️metal,🤖️robotic,🧱️concrete,🪵️wood}/🧩️component/🔣️.json`. Only contributed catalogs were enumerated here. `🧬️schema/💡️inferences/🦀️.rs` in the shared tree now constructs a cylinder for PocketCut; the schema documentation at `🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs:302` still says square.

## Proposed next complete slice

Target wood `cncRouter/pocket`: its actual `endmillDiameter` (default 0.012 m), `pocketDepth` (0.02 m), bed limits and existing depth/remaining-thickness rules provide a small, meaningful routed example. Add a schema-owned routed-pocket operation with cutter diameter, depth, a local planar centerline polyline and a closed target boundary (or an explicit circular pocket center/radius), persisted into the step rather than inferred later from mutable catalog data. Require a deliberate authored route; do not silently create a one-point generic plunge. Keep plunge and unrelated finishing operations separate in the taxonomy.

Validate finite positive parameters, bounded point count, at least two distinct points, coplanarity, nonzero segments, path/target and swept-footprint containment in machine/stock bounds, depth/remaining material, and all existing capability rules at insertion and edits. For a capability named pocket clearance, validate coverage of the target by the cutter footprint, including center and boundary, or explicitly expose a routed pass as a distinct operation; an arbitrary contour alone does not clear a pocket. Define world/stock/step coordinates and the top-face/depth convention once; reject unsupported tilted or ambiguous placements. Provide progress and cancellation for costly coverage and booleans. A valid example can use an authored finite raster path with stepover no greater than the cutter diameter and a circular or polygonal bounded pocket; ensure the actual target boundary is fully covered.

Current `✏️editor/🫧️transient/👆️placement/🦀️.rs:6-20,67-81` retains only capability IDs and one hover position. Extend the interaction to collect route vertices/target and preview the same validated operation, then commit via mutations; expose equivalent structured command input so a language-agnostic fixture can drive it. Serialization and schema variants must carry the route through text, binary and SQLite representations and step updates. Ensure replay signatures include the route; preview and replay must share the same operation derivation.

## Native geometry building blocks

`🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧱️primitive-and-curve-constructors/🦀️.rs:17-20,32-56,96-100` offers native cylinders, lines, circles, polylines and planar faces. `⏱️operation-jobs/🦀️.rs:567-580,588-589` exposes `extrude_wire_sync`, `extrude_sync`, `sweep_sync` and `compound_cut_sync`; existing Boolean cut/fuse are used by Process3D replay. A safe initial constant-axis, planar straight-segment implementation can form each exact swept cutter volume from a rectangle of width cutter diameter along the segment, extruded by depth, plus endpoint cylinders, then union or compound-cut these volumes. This gives rounded ends without treating a horizontal circular-profile sweep as a vertical milling cutter. For arbitrary curves or tool-axis changes establish the kernel sweep/profile contract and test it before extending the route model; merely passing a circular profile to `sweep_sync` does not prove correct flat-end milling semantics.

Use a language-neutral fixture with a single straight segment wholly inside stock: independent analytic swept volume is `(2*r*L + π*r²)*depth`, with stock intersection arranged to include the full swept volume. Assert bounds, remaining volume, successful geometry and round end caps against an independent third-party geometry implementation; add multi-segment/coverage, invalid path, bed/stock boundary and preview-versus-committed tests. Avoid claiming full round-pocket clearance from that one straight-pass test. No build or test was run during this audit.
