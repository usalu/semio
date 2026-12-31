# 🏷️ Names that live asks for and nobody defines (31 December, 03:41)

From two readings of the source (`name-gaps.py` 23 findings, `rust-names-2.py` 13 more). Nothing here is compiled; `glTF` and `energy` have shown that such findings are real. "Since" is when the asking name first came to live, by the journals.

## First: those that may stop a library
| Place | Missing | Asked for by | Since | Last writer | Next step |
|---|---|---|---|---|---|
| glTF editor | `opaque_glb_export_controls` | `✏️editor/🦀️.rs` | 30 Dec 17:26 | g1-m10 | **Found:** defined in g1-m10's unsent viewport (30 Dec 18:42), part of `m10-gltf-0049-stage` |
| glTF retained import | `composite`, 12 files | `🎞️retained-import/…` | 30 Dec | g1-m10 | Probably in the same set; compile that set |
| Process editor, also cad and sourcing | `OriginalHostConfigurationMutation` | process `editor-impl` and `🧰️kit`, cad, sourcing | 27 Dec 07:55 | g1-m03 | **Cause found:** defined on live; the plugin library exports its three siblings and leaves this one out, in two places. `plugin-host-mutation-stage` (1 file), not compiled yet. No machine has to be asked |
| Renderer | `canvas_palm_rejects`, `set_canvas_pointer_type`, `request_all_canvas_pointer_gesture_cancels`; in a test `CANVAS_PALM_PEN_GRACE_MS` | `🛎️frame-actions/🎮️interaction-state/🦀️.rs`, Shell `🔁️deferred-menus` | 22 Dec 18:24 | g1-m21 (30 Dec 04:24) | **Cause found:** all four are on live, the scene state's export list lacks them. `scene-state-exports-stage` (1 file), not compiled yet |
| Agent bridge | `agent_mode_target` | `🌉️agent-artifact-route/🦀️.rs` | 23 Dec 07:36 | g1-m21 | Ask g1-m21 for `🔗️AgentBridge/🎯️targets/🧊️wgpu/🦀️.rs` |
| Hub stdio, generated | `standards` of html | `🤖️generated/🧩️mutations/🦀️.rs` | not in the journals | generated file | See what generates it |
| Flow, form window | `ui::field` with 1 instead of 7 arguments | `📝️form/🦀️.rs` | 24 Dec 19:06 | g1-m22 | Read both sides; three files have the same shape |
| Sequence, tables; also the vcs plugin | `semio_s_artifact_stdio_semio_table_model`, `…_value_model` | `🔖️v1/📊️table/🦀️.rs` in and out | 24 Dec 01:16 | g1-m17, hub, g1-m21 | **Cause found:** two entries missing in the Cargo.toml of `sequence-v1` and `vcs-v1`; both workspaces declare the crates. `table-entries-stage` (2 files), its locks are queued |
| Acoustic | `semio_framework_pack` | `📦️room-exchange.rs` | 30 Dec 17:30 | hub | **Closed:** the entry is in the Cargo.toml (seen 04:01) |
| glTF edit rules | `kinds` | `🧭️edit-rules/🦀️.rs` | 20 Dec 12:21 | g1-m10 | With the glTF set |

**Mended:** `PREFIX_TEXT`, `PrefixedOctets` (landed 02:46); energy's editor (`tool-run`, `State`, one borrow).

## In test code only
`energy_snapshot_with_state`, `default_document`, `kit_catalog_artifact_kind`, `retained_command`, `type_guidance_request_tests`, `type_input_tests`, `editor` (ifc). They stop no library.

**Found by compiling (g1-m17, 04:03 to 04:08):** the tests of `semio-os-store-one-item-operation-wire` use `semio_framework_value::testing`, which exists only with the feature `testkit`; the crate has no test dependencies. `one-item-testkit-stage` (1 file), the library itself compiles. None of my readings looks for features.

## Searched and not found
The defining text of the names above is in none of the saved unsent files of any machine, except the glTF viewport. Those copies are incomplete (g1-m10: 61 of 108 in two folders), so this does not say that it exists nowhere.

## Beside this list
remote-cache-exec checks the whole workspace `🌎️hub` with one compile job (64 crates with about 4,400 below them). Its result replaces reading by compiling for everything the hub uses.
