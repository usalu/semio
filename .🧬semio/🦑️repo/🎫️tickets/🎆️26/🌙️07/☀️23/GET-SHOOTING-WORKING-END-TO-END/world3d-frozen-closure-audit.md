# Frozen World3d closure audit

The release stage names `~/.rb/shooting` as its frozen root. The current live scene-lanes import the new rig reader; the live rig lane represents variants as a map. Overlaying only those missing imports onto older rig consumers risks an incompatible mixed contract.

A static relative-import walk from the selected scene-lanes, scene-schema, instance layers, mesh renderer and GLB surface, plus rig reading and the rig component, found the following live files changed or absent in the frozen tree. Paths are relative to the renderer's `🧱️elements/🌐️World3dHost` directory:

- `🎞️rig/🟦️.tsx`, `🎞️rig/📖️reading/🟦️.ts`, `🎞️rig/🧬️lane/🟦️.ts`, `🎞️rig/🔲️drawn/🟦️.ts`, `🎞️rig/🎨️variants/🟦️.ts`, `🎞️rig/⏯️transport/🟦️.ts`, `🎞️rig/🎭️stage/🟦️.ts`, `🎞️rig/🎭️stage/🦵️draw/🟦️.ts`, `🎞️rig/🎛️transport-bar/🟦️.tsx`, `🎞️rig/📷️view/🟦️.ts`, `🎞️rig/🦴️pose/🟦️.ts`, `🎞️rig/🦴️pose/🦵️influences/🟦️.ts`, `🎞️rig/🦵️gpu-skin/🟦️.ts`.
- `🧱️instance-layers/🧶️texture-retry/🟦️.ts`, `🧱️instance-layers/🧩️merged-layer/🟦️.tsx`, `🎨️mesh-render/🖼️image-store/🟦️.ts`, `🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts`, `🎨️mesh-render/📦️mesh-body/🟦️.ts`, `🎨️mesh-render/🧶️surface-material/🟦️.ts`, `🎨️mesh-render/🌲️surface-raycast/🧭️deformed/🟦️.ts`, `🧩️glb-surface/🎨️material/🟦️.ts`.
- Changed dependencies include `🔗️instance-selection/🟦️.ts`, `📐️working-plane/🟦️.ts`, `🌤️view-environment/🟦️.ts`, `🎯️marquee-and-bridges/🟦️.tsx`, `⏳️mesh-loading/🟦️.tsx`, `🌐️http-mesh-transfer/🟦️.ts`, `🫙️byte-file-source/🟦️.ts`, and `🪟️status-rail/🟦️.tsx`.

The selected scene, layers, mesh and GLB entry files also differ and are already listed by the release script. This is a conservative static import closure, not proof every difference must be overlaid. Imports crossing the World3d directory, dynamic imports, semantic compatibility, concurrent changes and native/browser receipt bindings require separate validation. Pin and recheck a coherent source snapshot, then validate the resulting full overlay's imports and exports and run the receipt-bound browser gates; file existence alone is insufficient. No source or release artifacts were modified in this audit.
