# 🔎️ Oversized edits of a shared document: can they still reach its store? (2026-12-23, read-only)

**Answer: yes, through many paths.** The source refusal applies only when all of these hold: the batch publication path,
`publication.outbound`, no open or streaming transaction, no amend, and the artifact installed an original-message admission.
Lines are from the live tree at about 19:15 and move while others edit.

## Short paths
`S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `P` = `…/🔨️modules/🔌️plugin`,
`B` = `S/⚙️engine/🧳️bundle/🦀️.rs`, `L` = `S/⚙️engine/🎞️live/📥️lifted/🏪️store`.

## The existing check
- `B:395` enters `📬️commit` only if `outbound && !transaction_open && amend target none && original_message_admission.is_some()`.
- `📤️message/🦀️.rs:19-20` returns early without the admission.
- `S/🧵️operation-wire/📤️edit/👁️.rs:27,32,34` checks **the forward payload only**. `InversePayload` is `0` on this route.
- The admission is installed only by some artifacts of draw, raster, fem, process, puzzle, remodel, energy and stdio (`rg with_original_edit_message`).
  Block, note, writer, layout, cad, norm and others do not install it.
- `outbound` means "a backbone is attached" (`📬️typed-operation-unit/🦀️.rs:~510`). The wgpu shell binds one on every document open
  (`🐚️Shell/…/📎️sync-attach-and-open/🦀️.rs:163`), so this does not tell a hub document from a folder document.

## Paths
"Store" means the edit is recorded in the document store of a shared document.

| # | Entry path | Store | Evidence | Today |
|---|---|---|---|---|
|1| Typed command, admission installed, no transaction | no | `B:395`, `👁️.rs:34` | refused. Inverse not measured |
|2| Typed command, artifact without admission | **yes** | `B:395` false, falls through to the ordinary publish at `B:~440-520` | sent with diff and inverse, withheld by the actor |
|3| Any typed command with a `sync_bounded` op | no, for those ops | `📬️typed-operation-unit:496`, `S/🎮️one-item/🦀️.rs:72-90` | refused (`sync.edit-too-large`), cap is `CUT - 4096`, also for local documents. Other ops unchecked |
|4| Tool transaction, streamed ticks and closing append | **yes** | `B:395` (`transaction_open`, amend target), `B:~420-437` | recorded |
|5| Amend | **yes** | same branch | recorded |
|6| `dispatch_emit` route (`Apply`, `AppendTransaction`, `CommitTransaction`) | **yes** | `P/…/📤️emit/🦀️.rs:262,674`; `L/🛰️history-lane…:114-170`; `L/📣️replay-invalidation…:303-360,393` | only the 64 MiB edit cap (`🛰️history-lane…:133`); appends have no cumulative cap |
|7| `transaction_commit` of a proposal | **yes** | `P/…/🔀️transactions/🦀️.rs:138` | cold `Apply` |
|8| `ingest_operations_text` | **yes** | `P/…/🔌️plugin-app-impl/🦀️.rs:1201` | cold `Apply` |
|9| Undo / redo | no new large payload | `S/…/↩️supersede-undo-redo…:211-232` | transition carries ids only |
|10| History time travel (supersede, new input) | **yes** | `…:13,138`; `L/🧮️time-travel…:332-345`; `📡️replication/…/🔀️transition/🦀️.rs:481` (infallible) | replacement payload unmeasured |
|11| ToolRun finalize | as rows 1/2 | `P/⏯️tool-run/…/📤️publication-and-member-refresh/🦀️.rs:30-40` (requires admission) | checked unless it amends |
|12| Member (child) documents | **yes** | `begin_member_apply_batch` passes `outbound=false` (`🖱️store-cursor-operations`) | no check; payloads go over the parent lane (`P/…/🪆️children/…:371-393`) |
|13| Paste, media import, plugin imports | **yes** unless row 1 or 3 applies | they are commands, so rows 1-8 (**inferred**, not traced per verb) | depends on route |
|14| Agent / MCP writes | as rows 1-13 | MCP binds the guest backbone (`🌉️mcp/…/📂️documents-and-backbone:127-140`) and uses guest commands (**inferred**) | no extra check |
|15| Hub inference | no | `🌎️hub/💡️inference/✉️command/🦀️.rs:8,133` (4096 bytes each) | bounded |
|16| Archive merge | **yes** | `P/…/🗃️archive-merge`, `merge_persisted_history` (`🧯️close-host-drop…:166-197`), `ingest_remote` | recorded as remote and not announced, so never reaches the hub |
|17| Remote ingest from the hub | no | `🌎️hub/…/🔌️document-socket/🧱️types:307` | hub refuses first |
|18| Native actor | does not refuse | `📨️actor-hub-frames…:203`; `🎬️actor-construction…:~395-412`; `🔗️actor-hub-link…:460-476` | persists, then withholds; lenient `decode_envelopes` |
|19| Wasm actor | does not refuse | `🚇️wasm-actor-relay…:17` | withholds |
|20| Browser worker | does not refuse | `👷️worker/🛰️hub-relay/🟦️.ts:53`, `📮️hub-outbox/🟦️.ts:210` | withholds |
|21| wgpu shell | relay only | backbone binding above | none |
|22| Non-guest writer (`LocalMutations` to an actor) | **yes** (folder log) | `🎬️actor-construction…:~389-395` | no check before persist |
|23| Server or CLI writing to the hub | no | hub `undeclared_batch_refusal` | refused. No CLI writer of operations found |
|24| Attach after large edits exist | **yes** (already stored) | reactor uses `attach_hot_backbone` (`📄️document/🦀️.rs:350`), no history announce; cold `attach_backbone` (`↩️…:281`) announces everything | hot: old edits stay unsent. Folder restore marks them `local_only` (`📁️actor-folder…:165-175`). No "share later" upload found (searched by name only) |
|25| Several ops that only together exceed a limit | per-op limit is per op, so allowed | `👁️.rs:34`; batch cap 64 MiB (`🔗️causal/🦀️.rs:150`); only `sync_bounded` has an edit sum (`one-item:81`) | wasm withdraws a frame over the socket ceiling |

## When `withhold_unshareable` is removed (inferred)
The hub stays the backstop (`undeclared_batch_refusal`, verified). Rows marked yes would then be recorded locally, refused by the
hub as a whole batch, and depend on the actor's retraction to leave the store. I did not trace that retraction end to end.

## Question 2: one place?
**There is no single existing place.** Edits are recorded through several routes: batch publication (`B`), cold replay
(`replay_mutations`), supersede, remote ingest and merge. `announce_operations` (`L/📣️replay-invalidation…:112`) sees most
outbound envelopes but runs after the edit is recorded, and row 1 bypasses it.

## Recommendation
One store-level rule, `refuse_unshareable`, gated by an explicit "this document sends" flag, called where typed mutations enter:

| Call site | Covers | Misses |
|---|---|---|
| `admit_apply_batch_for_purpose` and `begin_apply_batch_owned` (`S/⚙️engine/🧱️store-components/…/🖱️store-cursor-operations/🦀️.rs:~280, ~400`) | every batch publication: typed commands, transaction ticks, amend, ToolRun, member, media, all artifacts | inverse size (not yet known) |
| `replay_mutations` (`…/📬️store-owners-batch-fold-and-history/🦀️.rs:~420`), before the store is mutated | cold `Apply`, transaction open and append (rows 6-8), diff **and** inverse | supersede |
| `supersede_input` (`L/🧮️time-travel…:332`) | time travel replacements, also at draft preview | |

- **Flag:** the host sets it in `DocumentBackboneBindingCommandV1` (`P/📡️backbone/🔗️binding/🦀️.rs:30`). Member stores inherit it from the parent.
- **Smallest interim step:** widen `for_gesture_iter` at `📬️typed-operation-unit:496` from `sync_bounded` ops to all ops when the document sends.
  This covers rows 2, 4 and 5 for typed artifact mutations only. It does not cover rows 6-8, 10 or 12.
- **Inverse:** the hub limit counts diff plus inverse. The original route sends no inverse, the others do. Define one rule and test it
  against `decode_document_backbone_envelopes_exact`.
- **Archive merge:** refuse in `merge_persisted_history` for a sending document, since those events are never sent.
- **Attach / share:** refuse sharing (or require a new checkpoint pair) when the history holds an operation over the limit.
- **Cost:** the check encodes each operation once; a `byte length up to limit` measure would avoid allocating large payloads.
- Keep the actor and hub refusal with retraction as the backstop.

## Verification status
Read in source: the rows with line references. Inferred: rows 13 and 14, the effect of removing withholding, and that no
other host calls cold `attach_backbone`. Nothing was built or run.
