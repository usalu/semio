# Staged World3d gesture owner

Prototype `t` failed after editor spawn because its older staged World3dHost rendered `GestureBarV1` without the required owner. The current gesture bar uses the owner as a WeakMap key. The live World3dHost passes `core.gestureOwner`; its already-current scene-lanes provides the shell root or a local object. The staged World3dHost, pointer-and-drop owner and its active utility were synchronized from live with SHA-256 values below, followed by their required imports.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx` `0ea757fd711a916d891a0fa49e7de9cf8dc844443fde8951f5011476dcba8907`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🟦️.ts` `3fe0d2c1ba8697eba136d7d79fef767850ef4349a55f62ee819cf1d4e5912629`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts` `c6962667535fc21f361c997a0882d688b82d05c07b812d14230ef45ead2408e3`

Static linkage checked 2,484 modules with zero problems. The completed check does not establish packaged Chromium behavior or guest compatibility; those require the next browser run. The existing prototype and compiled guest were not changed.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧩️glb-surface/🟦️.tsx` `9d7b52ea6f309aa1a4acc0cbdc151018e21d834e2abb06d61802fed726b7601f`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔍️view-fit/🟦️.ts` `d91592b6206b3cebe34b4f78ea0d6f60566df8b95e0fe97a6bb1a4a2c393daa8`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️surface-controls/🟦️.tsx` `9d408256e913c7252f4e1078616697d7847d2bb2e0c429b7004a77b2ee2ab497`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/🛫️opening/🟦️.ts` `274acbcc260d577d8684109bae369d00c4120b7c1973de1efb457a455c7dbe49`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔲️shot-frame/🟦️.ts` `ff182413d5c71e84df716fcf304b120e9ad3e750a50bfbdc6b9d0d8851391670`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖌️surface-brush/🟦️.ts` `d4a80eb55041788eb78de122acd81734a457ef1143f1cb1b3db642bab11bc120`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖌️surface-brush/🪝️use-surface-brush.tsx` `334fed62b773ea94db137107100a3c93c719f8316de8252706c972e1569e1181`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🟦️.ts` `8330e325008a709446958b01a2fe24d2897455b202aabcd60bb87c4722e51d68`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🪝️use-surface-drag.tsx` `ce36c9ab9ac5910ef62ccc51868b1230af99e575aedad249e4edf9772e93d16a`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🪟️status-rail/🟦️.tsx` `683d7a9dd05d7d55419fa250d72a38e3bd3ff6048209f9b789b32a99183c25fa`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🧷️panel-exports/🟦️.ts` `684ed2101b3d8546a6030774508d9c19729ad92cb896e16c07e1a370962af259`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx` `df9315e447ea1b75b727aaeaf39043686ab493a05f8dedcd77892d5ae823c520`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🌲️surface-raycast/🍰️sliced-index/🟦️.ts` `b1abfdcc803075d728dff1ff52f5393c6510426767d90ac029d8c571f965b6e2`
