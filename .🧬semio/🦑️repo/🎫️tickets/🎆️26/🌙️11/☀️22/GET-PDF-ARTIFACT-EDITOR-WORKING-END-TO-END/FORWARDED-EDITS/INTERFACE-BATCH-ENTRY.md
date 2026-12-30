# Interface batch entry: versioned edits (2026-12-23)

Row for `INTERFACE-BATCH.md` (replaces "open"): **Versioned edits | yes | No host returns anything that identifies the effect behind a forwarded action. One optional `forwardedRequest` on the invocation is added.**

## Why the guest cannot do it alone
`R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `H` = `R/🏛️ShellHost/⚡️host-effects`.

| Return path | Returns | Evidence |
| --- | --- | --- |
| Browser, delayed or direct `dispatchAction` | nothing: `action`, `args`, `delayMs` are read, `req` is dropped | `H/🔁️dispatch-media-and-extension-effects/🟦️.ts:24` |
| Browser, file open | nothing: `req` not read | `H/📥️document-load-effects/🟦️.ts:124` |
| Browser, media frames | nothing: `req` not read | `H/🔁️dispatch-media-and-extension-effects/🟦️.ts:58` |
| Browser causal key `dispatch.order` | host queue key only | `R/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts:606` |
| wgpu: dispatch, media, file open | `req` dropped by `..` | `R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:281`, `:285`, `:329` |
| MCP headless hop | `req` dropped by `..` | `🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:227` |
| Extension answer | **`req`** | `R/🏛️ShellHost/🔌️extension-runtime/🟦️.ts:118-142`; MCP router `:71` |
| Task result | never leaves the guest | |

Matching on action and arguments cannot work: a forwarded action and the same action from a person are identical, so there is no "claims to be forwarded" to refuse.

## What the step adds
Only the return direction. The effects already carry `req`; WIT effect records, `Effect` and `ActionMeta` do not change. No struct that plugin code builds changes.

- Envelope: optional `forwardedRequest` next to `address` and `arguments`. The guest reads the raw envelope (`…/📥️custody/🛂️manifest/🦀️.rs:54-59`, which refuses unknown fields today, hence the version step). `CommandInvocation` in Rust stays as it is.
- `PureCommandRequest` gets the same field for the MCP hop (no plugin code builds it).
- TypeScript: the invocation types and the exact-record whitelist (`🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts:298-299`).
- Hosts echo `req`: the three browser sites above, the wgpu deferred-action entry, the MCP hop.
- No version constant is raised by the package's own patch.

## Guest side
- At the three stamp sites the framework replaces the plugin's `req` (not unique: the PDF editor uses 117 and 119) with a fresh random one below 2^53, because TypeScript decodes it as a number (`🎭️actor/🖼️wire-turn/🟦️.ts:248`). It records `req → document identity`.
- Identity: the replacement counter is enough, because the records die with the instance.
- Records are in memory only. After a crash and restore they are gone, so an old action is refused. No checkpoint change.
- `forwardedRequest` without a record, or with another identity: refused, **not retryable**, before any handler. Without the field: a direct action, unchanged.
- The lookup comes **after** the `document.loading` refusal, so a record survives the shell's retries of the same invocation.
- Removal and bound: see `INTERFACE-BATCH-PATCH.md`, which supersedes eviction: at the bound a new forwarding is refused.
- Extension answers and task results need no wire: record at the call, check on arrival. This part can be built before the step.
- Messages: a refused edit shows `document.replaced` (English, German) once; `view_only` verbs and continuations drop silently.

## Tests the package owes
Law: the fixture in `interface-batch.patch`. With a real instance (`shard_turn`, as in `natural_file_route_checkpoints_a_runtime_while_one_instance_imports`): edit and remote edit in between are admitted; file import and archive load refuse before any handler; **crash and restore, then an old forwarded action reaches the same instance id and is refused**.
