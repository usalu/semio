# Wgpu Shell Original Effects Restore (2026-12-15)

File: `shell/targets/wgpu/staging/window-actions/settings-and-dock-persistence/rs` (stale write from m20 clobbered it).
Lost copy: `.cache/f/lost/1797273530529-000000-g1-m20/<same path>`.

## Restored from the lost copy
- `queue_original_host_effect` (DocumentOriginalOpen/Poll/Read/Close/Abandon via `sync.original_source`).
- `queue_original_upload_effect` (DocumentOriginalUpload* via `sync.original_upload`).
- Routing arms in `apply_host_effects_until_load`: Upload* to the upload handler, `HostRequestCompletionAck` (retires guest effect), `DocumentOriginal*` to the host handler (non-wasm).
- `queue_program_host_effects(controller_id, owner, effects)`, still called from `backbone-and-check-in:51` and `dispatch-app-switch:232`.

## Adapted to the newer current code
The current file renamed the lost `owner` to `action_owner` and replaced `queue_host_effects_owned` with `queue_owned_host_effects(controller_id, effects, action_owner)`; it also uses `deferred_actions.push_owned`. Kept all of that. `queue_host_effects_owned` is not restored as a separate function: `queue_program_host_effects` is now a thin wrapper that calls `queue_owned_host_effects(.., Some(owner))`. The restored arms use `action_owner`.

## Dependencies verified present (no further restore needed)
`DeferredHostEffects` (surfaces/component, field `action_owner`), `settle.held_host_effects`/`held_host_continuation`, `sync.original_completions`, `ShellOriginalCompletion`, `ShellOriginalRetirementExchange`, `sync.original_upload` (`ShellOriginalUploadState`).

## Verification
`repo cargo ... check -p semio-renderer-wgpu-shell-window-actions --manifest-path Cargo.toml` (member of the root workspace, not `framework/Cargo.toml`). Outputs: `🗑️generated/claude-1214/shell-window-*`.

## Result: blocked upstream, not by this file
Two runs (`shell-window-actions-check.txt`, `-check2.txt`) stop at `semio-plugin-host-guest-runtime` before reaching the shell crate:
`guest-runtime/guest-runtimes-and-test-doubles/rs:146: E0046 missing post_apply_edge_context` in `impl ...pure::HostWithStore<ActorHostState> for HasSelf<ActorHostState>`.
The generated WIT binding gained `post-apply-edge-context` (the `pure` trait already has a `-1` default and a free function); the async concurrent impl lacks it. This is another agent's in-flight WIT change, not touched here. A stub like the neighbouring `original_query_actor` (`async fn post_apply_edge_context(_accessor, _index: u32) -> i32 { -1 }`) would likely unblock it.
The shell crate and its dependents are therefore NOT yet compile-verified. Rerun the same command once that impl lands, then check direct dependents (shell-actions, shell-frame-pumps, shell-pointer, ...).
