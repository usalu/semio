# Staged frontend linkage repair

The 2026-12-29 stage linkage run failed on eight missing exports. The live frontend owners and their immediate newly required dependencies were copied into `/Users/ueli/.lp/stage` only. No Rust or compiled guest artifact was changed. The final linkage run `20261229T124044912Z-14623-wu8cka` checked 2,457 modules with zero problems. This checks static linkage, not Vite bundling or browser behavior.

Paths below are relative to the stage root:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🎊️instance-celebration/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎨️mesh-render/🎊️instance-celebration/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎛️gesture-bar/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts`
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🌲️forest-pavilion/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🛬️import-outcome/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🔤️keybinding-text-interpretation/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/menu.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🔔️replaced-notice/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🗂️catalogue-drop/🟦️.tsx`
- `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🟦️.ts`
