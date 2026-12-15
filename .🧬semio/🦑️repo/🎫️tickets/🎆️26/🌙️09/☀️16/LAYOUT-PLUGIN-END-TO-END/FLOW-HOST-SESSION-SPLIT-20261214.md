# Flow Host Session Split (2026-12-14)

Cause: `semio-os-flow-host-session` closure was 263472 bytes (100.5% of the 262144 byte cap), 21 files, 2945 lines. Admission would refuse it.

## Result

Measured with `admission-preflight.ts` (lib, host and wasm32 cfg identical; lib-test adds at most 42 lines). Caps: 262144 bytes, 32 files, 4000 lines. Every crate is at least 25% under every cap (limits: 196608 bytes, 24 files, 3000 lines).

| Crate | Dir (under `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/`) | Contents | files / bytes / lines |
|---|---|---|---|
| `semio-os-flow-host-session` | `🎞️session/📦️packages/🦀️rust` | `FlowEvalSession`, its state and window ticks, close and retirement, baseline and eval JSON, preview tessellation cancellation, extension generation and retention, eval status JSON, node graph extras, session and work publication, io | 16 / 184455 (70.4%) / 2231 (55.8%) |
| `semio-os-flow-host-preview-status` (new, upstream) | `🔭️preview-status/📦️packages/🦀️rust` | tessellation and evaluation phases, progress, status and outcome values | 1 / 15240 (5.8%) / 358 |
| `semio-os-flow-host-invocation` (new, upstream) | `📤️publication/📡️invocation/📦️packages/🦀️rust` | `FlowInvocationOrigin`, its lease and entry, `FlowInvocationOriginWork`, re-exports of the host-source invocation modules | 2 / 16815 (6.4%) / 133 |
| `semio-os-flow-host-receiving` (new, downstream) | `📥️receiving/📦️packages/🦀️rust` (root `📥️receiving/🦀️.rs`) | completed-preview receiver and ledger fold, evaluation-reply receiver; mounts `📥️preview/🦀️.rs` and `📥️evaluation/🦀️.rs` by `#[path]` | 3 / 47894 (18.3%) / 236 (243 with tests) |

Dependency direction: `preview-status` and `invocation` are leaves of the session; `receiving` depends on `session` and `preview-status`, never the reverse. Source files did not move; only the two new crate roots, three manifests and three `📋️project.json` are new.

## Why this cut

Everything under `⏱️eval-session` and `🧾️eval-session-state` is an inherent `impl FlowEvalSession`, so it must stay with the type. The cut followed what could leave:

- Status vocabulary (`preview-status`) had no use of the session beyond a doc link, so it became an upstream leaf crate (`neural_engine` and `semio-framework-value` only).
- The invocation origin and its funded work (`📡️invocation`, `📥️origin-work`) are session independent; the session only stores `FlowInvocationEntry` rows of it.
- The receivers only take `&mut FlowEvalSession` and touch public state, so they became the downstream crate.

Not moved: `🚦️eval-status` (its pure JSON helpers are used by `⏱️eval-session/🌡️baseline-tick-sync-and-eval-json`, its `flow_host_with_session` needs the session) and `🌊️node-graph-extras`.

## Code changes

- Session visibility: `FlowEvalSession.state` and `FlowEvalSessionState.neural_cache` are now `pub` (the receivers use them); new `FlowEvalSession::is_closing()`.
- Inherent session methods that used receivers moved onto the receivers: `FlowEvalSession::next_preview_tessellate_demands` is now `FlowPreviewCompletedReceiver::next_session_demands(&session, copy)`, `FlowEvalSession::resolve_preview_tessellate` is now `FlowPreviewCompletedReceiver::resolve(&mut session, address, cx)`. Callers (procedural 3d plugin `preview-eval` and `host/📥️preview/🧪️tests`) rewritten, no shim.
- The testkit-only `impl FlowEvalSession { test_evaluation_cache_len, test_inspect_evaluation_cache_original }` moved from the evaluation receiver file to the end of `🧾️eval-session-state/🦀️.rs` (inherent impls must stay in the type crate).
- `FlowInvocationEntry` is now `pub` in the invocation crate (was `pub(super)`).
- The session no longer re-exports moved names: `invocation_publication`, `preview_receiving`, `evaluation_receiving`, `PreviewEval*`, `PreviewTessellate*`, `PreviewChainStatus`, `FlowInvocation*`, `FlowPreviewCompleted*`, `FlowEvaluationReply*`, `FlowPreviewLedgerFold`.

## Dependents

- `semio-os-flow-host` (`🖥️host/🦀️.rs`, `📦️packages` manifest): `pub use` of `preview-status::*`, `receiving::*` and the three `FlowInvocation*` types next to its existing `pub use session::*`; `📨️pending` imports the invocation crate directly.
- `semio-os-flow-host-laws` (`⚖️laws/🦀️.rs`, manifest): the same `pub use` lines; test imports of `semio_os_flow_host_session::invocation_publication::` now come from `semio_os_flow_host_invocation`; new dependencies on the three crates and a `testkit` dev-dependency on `receiving`.
- Test files `📥️evaluation/🧪️tests/{🦀️,🔁️math-resume}.rs`, `📥️preview/🧪️tests/🦀️.rs`, `📡️invocation/🧪️tests/🦀️.rs`, `📥️origin-work/🧪️laws/📏️opportunity/🦀️.rs`: import from the owning crate.
- `semio-os-flow` facade (`🌊️flow/📦️packages/🦀️rust`): the same names exported from the new crates; `invocation_publication` stays the facade's public module name (`pub use semio_os_flow_host_invocation as invocation_publication`), so plugin callers `flow::invocation_publication::...` and `semio_os_flow::Flow...` are unchanged.
- Flow plugin viewer and connect-media-ports crates (`✏️s/🔌️plugins/🌊️flow/.../👁️viewer`, `.../🔗️connect-media-ports`): their only use of `semio_os_flow_host_session` was `invocation_publication::FlowInvocationOrigin*` in `⏱️flow-eval-tick`; dependency and paths switched to `semio_os_flow_host_invocation`.
- Procedural plugins (`🌀️procedural` 2d and 3d) call receivers through the facade, only the two rewritten calls above changed.

## Manifests

- All three new crates use `workspace = "../../../../../../../../.."` (root workspace; the invocation crate is one directory deeper and has one more `..` everywhere), appended to the root `Cargo.toml` members. `workspace-membership-audit.py` reports 0 and 0 (it also prints two unrelated `EXCLUDED-BUT-FW-OWNED` lines for the admission and package-boundary crates).
- `📋️build-owners.json`: three entries inserted next to the session entry (valid JSON).
- Not added: `🎚️mode/🦀️profile/📋️constraints/🔣️.json` lists `semio-os-flow-host-session` at opt level 2 for three groups; previous splits did not extend it either.

## Verification

- Admission measurement (`admission-preflight.ts`, `🗑️generated/claude-1214/preflight-out.json`): table above; all four crates pass every cap with at least 25% headroom.
- `workspace-membership-audit.py`: 0 and 0.
- `repo cargo ... check -p semio-os-flow-host-preview-status`: compiled clean (the upstream leaf). `-p semio-os-flow-host-invocation -p semio-os-flow-host-session -p semio-os-flow-host-receiving -p semio-os-flow-host -p semio-os-flow` (runs leaf1 to leaf9, last log `🗑️generated/claude-1214/leaf9.txt`) could NOT complete: every run ends in `semio-plugin-decl-app`, `semio-plugin-decl-surface` and `semio-plugin-job` errors (`ReservedJobOutcomes`, `ReservedOutcomeKind`, `BoundedFaultText` private, `admit_reserved_work` missing from `tool_contract`), which are the concurrent `semio-plugin-decl-app` split, and those crates sit below the session in the graph. No error in any file this split touched was reported; the new crates `invocation`, `receiving` and the session were never reached, so they are NOT compiled yet. Several runs also failed on machine memory (`cargo needs at least 1664 MB`).
- Not run because of that: the final Layout `--workspace` check, and test targets (laws crate, `--all-targets`).
- Outside this split: `semio-plugin-window-config/📦️packages/🦀️rust/Cargo.toml` had lost its `semio-framework-value-native-decoding-retirement` dependency (clobbered; `E0432` in `🧬️preview/🦀️.rs`). One line restored, the same one the value-decoding split added to its siblings.

## Next step

Once the decl-app split compiles again, run in this order and fix only errors in the files listed under "Code changes" and "Dependents" (most likely: a missing import in the new `📥️receiving/🦀️.rs` or `📡️invocation` roots, or a missed `pub`):

1. `repo cargo --store=shared --configuration=prototype --language=en -- check -p semio-os-flow-host-invocation -p semio-os-flow-host-receiving -p semio-os-flow-host-session --manifest-path Cargo.toml`
2. the same with `-p semio-os-flow-host -p semio-os-flow -p semio-os-flow-host-laws --all-targets`
3. the Layout `--workspace` check.
