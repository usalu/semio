# 🔎️ Audit: artifact state and history through MCP (read-only)

Scope: read-only audit. No source edited, no build run, no modifying git command.
Abbreviations (repo-relative):
- `MCP` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/`
- `STORE` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/`
- `SPR` = `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/`
- `REPL` = `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🦀️.rs`

## 1. What the artifact tools return today

| Tool / resource | Returns | Evidence |
|---|---|---|
| `artifact_open` | identity only: `artifactId`, `kind` (schema id), `artifactKind`, `contentStamp`, `sizeBytes`, `sessionDocument` (write path, byte sizes). No body, no history. | `MCP/🗿️artifact/🦀️.rs:142-187` (structured block 175-183) |
| `artifact_snapshot` | the `semio://artifact/{id}` body: `contentStamp`, `packBytes`, `sprBytes`, `untrusted.packBase64`, `untrusted.sprBase64`. Base64 bytes only. | `MCP/🗿️artifact/🦀️.rs:311-344`; body built at `MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:140-151` |
| `semio://artifact/{id}` | same body as above | `MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:177-200` |
| `artifact_validate` | `{artifactId, schema, validation:"canonical-pair", valid, untrusted.diagnostics}`. The owner's text mirror is computed and discarded (`.map(|_| ())`). | `MCP/🏠️workspace/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs:25-46` (discard at :33, diagnostics only at :41); handler `MCP/🗿️artifact/🦀️.rs:280-309` |
| `artifact_export` | plugin media bytes (`contentBase64`), `format`, `contentBytes`. Not a decoded document. | `MCP/🗿️artifact/🦀️.rs:346-462`; `contentBase64` at :442 |
| `semio://artifact/{id}/validation` | validation JSON, same shape as `artifact_validate` | `MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:182-185` |
| `semio://artifact/{id}/schema` | `{artifactId, schema, artifactKind, pluginId, appId}` | `MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:222-238` |

**Decoded snapshot: none is exposed over MCP.** The only byte-level outputs are base64 pack/spr (`artifact_snapshot`) and plugin media (`artifact_export`).

Decoded facilities that exist but are not reachable from MCP:
- **Text mirror (DSL + ops log), generic per owner.** `ArtifactTextFiles { dsl, ops }` at `STORE/🚪️io/📝️text/🗒️text-files-parsed-document-and-ops-log/🦀️.rs:8`. `print_document_text` at same file:363 and `print_document_text_with` at :372. Each kind's codec exposes `print_mirror` at `STORE/📦️codec/🦀️.rs:239` (`DocumentKindCodec::print_mirror`). Lookup is `document_kind_codec(schema)` at `STORE/📦️codec/🦀️.rs:264`: a linked Rust codec, or a plugin component codec via `ComponentDocumentCodec` at :212-218. The MCP wraps the plugin side in `MCP/🏠️workspace/🗂️guest-document-codec/🦀️.rs:126` (`guest_print_mirror`) and :44 (`print_mirror_verdict`). This is the closest thing to a generic, human/agent-readable dump. It is DSL text, not JSON.
- **JSON.** `StoreLive::snapshot_json` at `STORE/⚙️engine/🎞️live/📥️lifted/🏪️store/🧮️time-travel-reads-publication-and-supersede-inputs/🦀️.rs:374`; `StoreLog::envelope_json` at `STORE/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs:473`; the delegating wrappers at `STORE/⚙️engine/📥️lifted/🏪️store/📑️delegating-operations-and-publication/🦀️.rs:445-448`. No MCP caller.
- **SPR decoding.** `lane_schema_from_spr` at `STORE/📦️codec/🦀️.rs:273`; `lane_edit_ids_from_spr` at :282; `decode_history` at `SPR/📜️history/🦀️.rs:772`. The MCP uses `lane_schema_from_spr` only (`MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:222-238`).

Generic path to decoded JSON for any kind: `print_mirror` (owner codec, linked or guest component) gives DSL text; `snapshot_json` / `envelope_json` give JSON for the live store. Wiring those into an MCP tool is the missing piece. Caveat: the text mirror needs an installed owner codec. `document_kind_codec` returns `None` for an unknown kind, and `print_mirror` is only available when the codec is linked or mounted.

## 2. History

**What MCP reads**
- `semio://artifact/{id}/history` returns only `{"appliedEditIds":[...]}`. Source: probe store `applied_edit_ids()` or folder `read_applied` (`MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:240-249`; folder reader `MCP/🏠️workspace/📨️plugin-artifact-channel/📖️folder-pair/📜️history/🦀️.rs:16` returns `Vec<String>`). Not returned: redo ids, verbs, actors, timestamps, lanes, transitions, checkpoints, alternatives, messages, conflicts.
- Hub documents: `history` is refused with `PLUGIN_UNAVAILABLE` (`MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs:210`).
- Subscriptions include `/history` (`MCP/🧠️context/🦀️.rs:212`).

**What MCP writes or undoes**
- `history_undo` / `history_redo` take an `undoToken` only (`MCP/🦀️.rs:235-257`). Dispatch: `MCP/🔀️dispatch/🦀️.rs:878-928` (`fan_out`, `history_undo` :923, `history_redo` :927).
- Undo tokens are minted only inside an invocation report (`MCP/🔀️dispatch/🦀️.rs:646`) and at saga commit (:867). Each token holds `UndoMember::LocalGuestTransaction { instance, transaction_id }` (or a hub approval) and is scoped to the requesting session (`MCP/🎫️handles/🦀️.rs:186-196`).
- All MCP calls use the fixed session `sess_default` (`MCP/🦀️.rs:104-108`). The handle table is an in-memory `BTreeMap` (`MCP/🎫️handles/🦀️.rs:166`). TTL for undo handles is 24 h (`MCP/🎫️handles/🦀️.rs:64`), but a process restart drops them.
- Redo of a hub approval is refused (`MCP/🔀️dispatch/🦀️.rs:899-901`).

**Can history made by a human or an earlier session, without an undoToken, be undone or redone through MCP? No.** No MCP path reaches the store's undo stack for such edits. `fan_out` only acts on members named by a token, and only on guest instances owned by the MCP's own `ActionAdapter`. No MCP code references `ArtifactCommand::Undo` or `ArtifactNativeVcsRequest` (grep over `MCP/` is empty for these).

**Store and SPR capabilities, and their MCP reach**

| Capability | Where | MCP-reachable? |
|---|---|---|
| Revert / Reinstate of a list of mutation ids (author's own ops) | `REPL:131-135` (`HistoryTransition`), `REPL:243-269` (kinds) | No |
| Commit checkpoint, branch (alternative), checkout, repin, supersede | `REPL:137-145` | Only `framework.createAlternative` and `framework.commitCheckpoint`, which are routed (`MCP/🔀️dispatch/🔌️channel-port/🦀️.rs:97-125`, dispatch at `MCP/🔀️dispatch/🦀️.rs:360`, :482), but no production descriptor declares them; only test fixtures do (`MCP/🔀️dispatch/🧪️tests/🧫️fixtures/framework-history.json`). Not reachable with the production catalog. |
| `ArtifactCommand` Undo, Redo, UndoWithPolicy, UndoInLane, RedoInLane | `STORE/📬️command/🧬️schema/🦀️.rs:36-60` | No |
| Native VCS: Undo, Redo, CommitCheckpoint, CreateAlternative, CheckoutCheckpoint, SwitchAlternative | `STORE/🕰️history/🎮️command/🦀️.rs:33-40` | No |
| Switch alternative / checkout checkpoint on this replica | `STORE/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs:26` and :42 | No |
| Redo stack and lanes | `STORE/📒️ledger/🦀️.rs:90,100`; `STORE/⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs:409`; lane field `SPR/📜️history/🧬️schema/🦀️.rs:132` | No |
| Space-level commit, checkout, undo, redo | `STORE/📜️space-history/🏠️space/📥️lifted/🏪️store/🦀️.rs:271, 304, 328, 342` | No |
| Composition undo/redo group | `STORE/🧩️composition/🦀️.rs:853, 869` | No |
| Transactions (one undo step) | MCP `transaction_begin/commit/rollback` (`MCP/🦀️.rs` tool list, 29 names) | Yes, but they only make one undo token |

The store can keep alternatives, checkpoints and per-lane redo. MCP can reach only: artifact open and bytes, owner validation, export, `appliedEditIds`, undo/redo of its own tokens, and (in principle) the two framework-history commands. Not reachable: jump to an edit, branches/lines as a view, checkpoints, revert of arbitrary history, tags. The `HistoryTransition` enum has no tag variant (`REPL:131-146`); I did not search the rest of SPR for tags.

## 3. Snapshot at an arbitrary past point

Not reachable through MCP.
- `artifact_snapshot` accepts only the current stamp: any other `contentStamp` is refused with "only the current snapshot content is retrievable" (`MCP/🗿️artifact/🦀️.rs:338`). A `revision` argument is refused (:321).
- Hub checkpoint resource `semio://workspace/scopes/{space}/{doc}/checkpoint` is the current frozen canonical pair (`MCP/🏠️workspace/🔗️remote/💡️inference/🦀️.rs:171-182`; resource at `MCP/🏠️workspace/🛂️gateway-backend/🏛️gateway-backend-impl/🦀️.rs:104-119`). It takes no selector.
- Store/SPR can do it: `MaterializeTarget { LatestOnActive, AtCheckpoint(String), AtEditOrdinal(u64) }` at `SPR/💎️materialize/🦀️.rs:239-243`; `resolve_plan` at :392; `materialize_with` at :471. No caller outside SPR tests was found. Store time-travel reads: `state_before(mutation_id)` at `STORE/⚙️engine/🎞️live/📥️lifted/🏪️store/🧮️time-travel-reads-publication-and-supersede-inputs/🦀️.rs:130`; `applied_edit_mutations(position)` at :56; `begin_report_replay(from)` at :162.

## Gaps and what I did not check
- Did not run builds, tests or the server. Everything above is from reading source.
- Did not check the plugin guest wasm side of `codec.print-mirror` or any `.wit` contract.
- Did not check the shell/UI undo path, so I cannot say whether a UI undo shares the MCP's guest instance. Did not check the hub's remote history beyond the `history` refusal.
- Did not check the production catalog (`✏️s/🔌️plugins/*/🔣️.json` and the generated catalog) for undo or checkpoint capabilities beyond a grep for the two `framework.*` ids.
- Did not verify `HandleTable` persistence beyond the `BTreeMap` field.
- Did not confirm whether `materialize_with` is exercised outside SPR tests (grep only).
- Did not read the `README.md` sections on history beyond the tables at the top.
