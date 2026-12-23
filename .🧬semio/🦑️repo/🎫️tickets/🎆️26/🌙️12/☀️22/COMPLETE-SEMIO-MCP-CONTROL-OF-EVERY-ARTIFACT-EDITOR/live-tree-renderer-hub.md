# Live tree: renderer, hub, UI

## Judged files

| Path | State | Decision | Reason |
|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🏛️space-admin-and-settle/🦀️.rs` | absent | deleted by its owner | g1-m21 delete 23 12:12; the module lives in 🪝️window-actions, not mounted at the old path |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🦀️.rs` | absent | deleted by its owner | g1-m10 delete 22 18:49; no missing mount or import refers to it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📐️projection/🧪️tests/🧫️fixtures/🔣️.json` | absent | deleted by its owner | g1-m21 delete 22 15:43; no missing mount or import refers to it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📐️projection/🧵️linework/🦀️.rs` | absent | deleted by its owner | g1-m21 delete 22 15:43; no missing mount or import refers to it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📐️projection/🪶️silhouette/🦀️.rs` | absent | deleted by its owner | g1-m21 delete 22 15:43; no missing mount or import refers to it |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🧪️tests/🔣️layer-wire.json` | absent | deleted by its owner | g1-m10 delete 22 18:49; no missing mount or import refers to it |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🧪️tests/🦀️.rs` | absent | deleted by its owner | g1-m10 delete 22 18:49; no missing mount or import refers to it |
| `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🧱️canvas2d-layers/🧭️gumball/🦀️.rs` | absent | deleted by its owner | g1-m10 delete 22 18:49; no missing mount or import refers to it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧪️tests/🧫️fixtures/🧭️routing.json` | absent | deleted by its owner | g1-m10 delete 23 00:02; no missing mount or import refers to it |
| `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts` | missing | copy-only by design | live callers use createNaturalSourceReceiptsV1 / NaturalSourceReceiptsV1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/🦀️.rs` | missing | copy-only by design | live state, navbar, deferred menus and frame actions use node_graph_obscured / context_holds |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts` | missing | copy-only by design | ControlKeybindingCallback passes the event, so live defaultPrevented guard is valid and newer |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs` | conflict | ported | gateway_exchange was called by 🎛️handle-doors and 📖️reads but not defined (compile error); transaction mount was already live |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🌎️hub/🏗️bootstrap/📨️document-routes/📦️packages/🦀️rust/Cargo.toml` | in-live | already covered | live already holds our edit |
| `🌎️hub/🗿️artifact-authority/🦀️.rs` | missing | copy-only by design | CasBlobExamined is used by tile-blob and artifact-creation |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧰️window-actions-and-commands/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs` | missing | copy-only by design | live defines tidy, shortcut query and ShellAnnouncement; removal only adapted the older copy |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` | missing | ported | palette chord now uses args_require_staged_form like its sibling call sites |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs` | conflict | already covered | replacement_guard causes are live; open_context_menu moved to 🪟️context-menu, which already uses args_require_staged_form |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧰️window-actions-and-commands/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs` | missing | copy-only by design | artifact_access is mounted and Effect::OpenWindow exists; removal only adapted the older copy |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-shell-shortcuts-palette/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs` | conflict | already covered | only method order differs |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts` | in-live | already covered | live already holds our edit |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts` | in-live | already covered | live already holds our edit |
| `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔤️tokens/🦀️.rs` | never published | copy-only by design | live has newer token values (DAG card constants); the copy holds older ones |
| `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔤️tokens/🐍️.py` | never published | copy-only by design | live has newer token values (DAG card constants); the copy holds older ones |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts` | in-live | already covered | live already holds our edit |

## Really missing mounts

All are read by test code only. None is in the journal index (48 h), `.cache/f/lost`, the build copy or commit f7277870b18d, except where noted, so none was restored.

| Missing target | Referencing file | Crate | cfg(test) only |
|---|---|---|---|
| `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/📦️original/🧪️tests/🦀️.rs` | `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/📦️original/🦀️.rs` | semio-framework-value-retirement | yes |
| `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/📄️string-token/🔣️.json` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/📄️string-token/🦀️.rs` | semio-framework-pack-json | yes |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/own-recovery.json` | `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/🦀️.rs` | semio-framework-value-native-receiving-original | yes |
| `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🎟️work/🧪️tests/📥️bank/🦀️.rs` | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛬️receive/🧪️tests/🦀️.rs` | semio-framework-dsl-record | yes |
| `🧰️framework/🔨️modules/🗣️dsl/🎟️work/🧪️tests/📥️bank/🦀️.rs` | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/intrinsic.rs (+1 sibling)` | semio-framework-dsl-record | yes |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️raster-upload-handoff.json` | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs` | semio-ui-prepared-staging | yes |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️scratch.tsv` | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs` | semio-ui-prepared-staging | yes |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️checkout.tsv` | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs` | semio-ui-prepared-staging | yes |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/🧪️tests/🔣️canvas-raster-transport.tsv` | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/🧪️tests/🦀️.rs` | semio-ui-wgpu-engine-surface | yes |
| `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-engine-unit/🎭️scene-host-overlay-body-and-frame-laws/🔣️funded-scene-turn.tsv` | `…/🎭️scene-host-overlay-body-and-frame-laws/🦀️.rs` | semio-ui-wgpu-engine | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🔣️raster-texture-reuse.tsv` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs` | semio-renderer-wgpu-scene-canvas2d | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🔣️raster-source-range.tsv` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs` | semio-renderer-wgpu-scene-canvas2d | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🔣️decode-shape.tsv` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs` | semio-renderer-wgpu-scene-canvas2d | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🔣️prepared-rasters.json` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs` | semio-renderer-wgpu-scene-canvas2d | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/projection-birth.json (journal: g1-m22 put 22 21:15, deleted 21:24)` | `…/🎟️typed-operation-slots/🦀️.rs` | semio-plugin | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/⏱️retained-progress-turn-bound/cadence.json` | `…/⏱️retained-progress-turn-bound/🦀️.rs` | semio-plugin | yes |
| `🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/🛰️offline-peer-laws/🦀️.rs` | `🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/🦀️.rs (include!)` | semio-hub | yes |

Not counted: `…` and `literal` targets inside test strings, repo-root-relative `path =` metadata, generated wasm and vendor files, TypeScript imports spelled with `\u` escapes.

## Noticed

- `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🍔️menu-bar/🦀️.rs:104` still branches on `definition.args.is_empty()`; it compiles and was left unchanged.
- No cargo, rustc or repo build was run.
