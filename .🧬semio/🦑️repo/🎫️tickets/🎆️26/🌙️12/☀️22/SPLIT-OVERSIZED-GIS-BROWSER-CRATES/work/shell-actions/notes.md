# ✂️ shell-actions split: `semio-renderer-wgpu-shell-transitions`

Folder `…/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔁️shell-transitions` (below shell-actions); modules in `🐚️Shell/…/📥️staging/🔁️transitions`.

## Moved (seam: transitions of the mounted app and document; none of it calls `dispatch_action`)
- 🪟️app-switch: switch_to_managed_app, switch_to_session_role, run_session_app_switch, install_extension_from_store, set_extension_enabled, uninstall_extension
- 📮️owned-turns: publish_gateway_transaction_turn, queue_space_route_loads
- 🔗️document-binding: detach_sync_backbone_internal, finish_document_open
- 🕒️invocation-history: observe_invocation_history, touch_space_index_artifact
- 🧵️shell-turn: ShellTurn, shell_turn
- role_switch_target: the existing `🔀️actions/🧱️chrome-paint-and-navbar` file, now mounted by the new crate

## Size (measure.ts, staged)
| crate | wasm32 bytes / lines | host bytes / lines |
|---|---|---|
| shell-actions before | 262672 / 3700 | 259737 / 3868 |
| shell-actions after | 226899 / 3342 | 223964 / 3370 |
| shell-transitions | 46907 / 595 | 46907 / 746 |

## API, delegates, visibility
- `ActionsCtx` keeps a delegate for every moved method (in `🔀️actions/🧺️bundle`), plus `as_transitions()`. So callers inside and outside are unchanged.
- `ShellTurn`, `shell_turn`, `role_switch_target`, `TransitionsCtx` are re-exported by shell-actions.
- No visibility widened: all moved items were already `pub`.
- New public type `TransitionsCtx` (15 `pub` fields, `of`, `as_session`, `as_window_actions`).
- External callers checked: shell-pointer (switch_to_session_role, detach_sync_backbone_internal), frame pumps (finish_document_open, observe_invocation_history, switch_to_managed_app), Shell tests (queue_space_route_loads, observe_invocation_history, switch_to_session_role, role_switch_target).

## Other files updated in the tree
- old Cargo.toml: added the new crate; removed semio-renderer-wgpu-contracts and semio-ui-retained-tree (no use left)
- test-support `SHELL_SOURCE_ROOTS`: new root listed BEFORE shell-actions (the switch-order test takes the first `async fn run_session_app_switch`; the delegate has the same text)
- `🧪️tests/📄️surface-document/🟦️.ts`: new source path
- wasm compiler fixture `rendererPackages`: new entry

## For the coordinator
- Add the member to the root `Cargo.toml` AND `🧰️framework/Cargo.toml` (lists shell-actions at line 960), plus lock and build-owners.

## Not verified / unsure
- Nothing was compiled or tested. Imports were checked by script only (textual).
- Live `🚰️frame-pumps/🧭️pumps/🦀️.rs` line 432 calls `finish_document_open(prepared)` with one argument; the live signature takes two (`hub_owner`). Native-only, not mine, left as is.
- `role_switch_target` exists twice (also in shell-window-actions' action-policy), as before.
- Old root may still carry unused imports that predate this change (save_text_file, app_owns_command, ArtifactSyncStatus, …).
- Scripts graph.py, split.py, roots.py, meta.py in this folder are the generation record (they read the LIVE files; do not rerun after landing).
