# A2: a remote document message is never lost silently (2026-12-23)

Patch `remote-delivery.patch` (TypeScript only, 20 files, not typechecked). `git apply --check` passes on the current tree **alone** and on a copy **after `import-safety.patch`**. It also applies after the full order `host-fault-effect`, `small-fuel`, `import-safety`, `view-only-pdf`. No Rust, so no crate sizes change.

## What holds what (before)

| Question | Answer |
| --- | --- |
| Durable log | Hub documents: the hub WAL, replayed as a tail after `SocketHelloV1` (`👷️worker/🔌️hub-connection/🟦️.ts:76-77`, `🛢️db/🔄️sync/🎞️hello-replay-tail-and-execution/🦀️.rs:216`). Folder documents: the folder archive. Documents shared only over `BroadcastChannel`: **no log on the host side** (`👷️worker/🚪️artifact-open/🟦️.ts:21`). |
| How a replica learns what it misses | Its frontier and resume token in the hello; causal `dependencies` and mutation ids in the events. |
| Does the worker keep a posted message? | No. It also records the ids as ingested before posting (`📡️hub-frames/🟦️.ts:122`), so a hub replay into the same worker session would be filtered out. |
| Guest dedupe | By id (`📡️replication/🔗️causal/🦀️.rs:566`, `⚙️engine/🧳️bundle/🦀️.rs:668`). |
| Causal gap | The later event is buffered as `Pending` and applied when its parent arrives (`causal/🦀️.rs:580`). The same pending id a second time is an **error** (`:569`). |

So "mark behind, then one replay from the log" is not available: not every document has a log, the worker filters a replay, and a replay is a burst that overflows the same port. The patch takes the other allowed rule: **the sender keeps each message until it is acknowledged.**

## Losses found
1. Shell queue full while no port: silent `return` (hook, `receiveDocumentBackbone`).
2. Refusal during a pending replacement: silent `return` (hook, `failDocumentBackbone`).
3. New: messages queued in a retiring port resolve `false` and are gone (`🛰️backbone/🔗️binding/🟦️.ts:373`). The test "a replacement begins while the port still holds messages" applies 1 of 40.
4. A burst beyond the port limit closes the document.

## Change
- **Worker** (`📬️document-feed`): lends the Shell at most 64 messages / 1 MiB, holds the rest in order. Every `documentBackbone` event goes through it (`emitEvent`).
- **Receipt**: the existing `BackboneMessage::Ack` with the existing `send` request (`🎭️artifact-actor` accepts it). No new message kind.
- **Shell** (`📥️inbound`): a message stays queued until a port took it, one at a time. A refusal is tried once more, then the existing visible failure. A whole drain is one folder write.
- **Browser actor path**: the 64 / 1 MiB caps of `retainBackboneBeforeBrowserActor` and `retainBackboneBeforeBinding` are gone. The worker already delivers these one at a time through the port, so it only needs the shared bound below. No receipts needed.
- **Behind**: sync state shows `connecting` (`ui.sync.connecting`, English and German). Local edits are untouched.

## A window that never confirms
| | |
| --- | --- |
| Bound per document | 16 MiB held by the worker, plus at most 64 messages / 1 MiB queued in the window |
| Bound for all documents of one tab | 64 MiB held; beyond it the largest holder fails, the others continue |
| At the bound | The document fails: notice in English and German, held messages released, connection stopped. Nothing is delivered after the gap, so a window that comes back sees the messages before it, then the notice |
| Tab closed or crashed | Each tab has its own dedicated worker (`🧵️backbone-worker/🟦️.ts:134`), which the browser ends with the tab; closing one document releases its share |
| Other tabs | Own workers and budgets. Whether the browser runs a hung tab and others in one process is its choice |

**Documents shared only between tabs.** The other tabs keep their full history. The affected tab has **no way back by itself**: `BroadcastChannel` keeps nothing, and a tab only announces its history when it attaches; it never asks a peer for theirs (`👷️worker/🚪️artifact-open/🟦️.ts`, `channel.onmessage`). The old notice ("Document restore failed: <code>") was wrong, so the patch adds:

- EN, with a log: "This window fell too far behind and stopped receiving changes to this document. Changes you make here are no longer shared. Close the document and open it again."
- EN, tabs only: "… It is shared only between tabs and has no saved history, so reopening it does not bring back what was missed: save a copy from a tab that stayed up to date and open that copy."
- German texts are beside them in `🪪️host-bootstrap/🟦️.tsx`.

## `documentArchiveReplaced` overtaking held messages: no reordering needed
The archive is merged event by event, only for events the store has not applied (`⚙️engine/📥️lifted/🏪️store/🧯️close-host-drop-and-pair-merge/🦀️.rs:166`). An id still pending in the guest has its parent earlier in the archive's causally closed log: ingesting the parent applies both, and the later copy of the id is `AlreadyApplied` (`causal/🦀️.rs:566`, `:580`). Held messages arriving afterwards are no-ops. An id that stays pending is not in the archive, and then no held message is a second copy of it. Two fixture cases cover this against a model that refuses a twice-pending id. This is read from the source, not run against the Rust store.

## Rust sync actors: the same loss exists, not changed
They ask no shell for confirmation, but they publish through `broadcast::channel(256)` (`🔄️sync/🖥️native/🎭️actor/🏠️native-artifact-host/🦀️.rs:63`, `🌐️wasm/🎭️actor/🏠️wasm-artifact-host/🦀️.rs:70`), which overwrites the oldest events when a subscriber lags. Senders: `📨️actor-hub-frames-acks-and-delivery/🦀️.rs:248,265`, `📡️wasm-actor-protocol-and-spawn/🦀️.rs:191,214`. Lag is **skipped silently** by `pump_events` (`🌐️document-socket-reactor/🦀️.rs`, `Lagged(_) => {}`; used by the MCP gateway, `🌐️hub-session-documents/🦀️.rs:158`) and by the wgpu shell (`🖐️pointer/🎬️shell-actions/🦀️.rs`, `Lagged(_)) => continue`).

Change needed: give `DocumentBackbone`, `RemoteMutations` and `DocumentArchiveReplaced` their own ordered queue per document subscriber that never overwrites, bounded in bytes like the feed. Pulling is the receipt, so no new message is needed. Passing the bound, and any remaining `Lagged` on document content, must end the subscription with a visible fault. Status and presence can stay on the broadcast channel.

## Evidence
Runs on copies: `mk.sh b t` builds the tree, `overlay.ts` serves patched text to alias imports, `dom.ts` stands in for vitest's jsdom. vitest itself was not run.

| Run | Result |
| --- | --- |
| `hook.test.ts`, hook code cut from the **current** tree | 5 pass, **11 fail** |
| `hook.test.ts`, patched tree | 16 pass |
| in patch: fixture test (new modules) | 17 pass |
| in patch: `🪟️unconfirmed` (real worker state: bounds, release, actor path) | 6 pass |
| in patch: `🔒️identity-document-ports/🧪️tests` (**the real hook**, `renderHook`, same fixture, notices) | 20 pass |
| `wiring.test.ts` | 2 pass |
| `cycles.test.ts` | the same one 12-file cycle with and without the patch |

Independent check: every history is compared with a topological replay by **`graphlib`** (`alg.topsort`, a repository test dependency): same events, every parent first, identical order on linear histories.

Correction: the first delivered patch also added a stray helper `edit.py` at the repository root. It is removed.

## Still open
- `ts-typecheck` not run.
- Any other consumer of the worker's `documentBackbone` events must send the receipt. Only the React shell was found.
- Only document messages are bounded; status and presence posted to a hung window queue in the browser as before. Hub frames waiting behind a browser actor that waits for its window were not examined.
- A bootstrap failure other than the bound does not reset the feed; the document is already failed visibly.
- No progress count while behind.
- The Rust change above.

## Only a run with a real hub can show
A join with a long tail; an import while a peer types; a replacement during traffic; that the guest returns from `receive` while an import holds its changes (package A), so receipts keep flowing and its half-limit cancel still triggers; that the sync label returns to live; a really hung window.

## Folder and window hold different documents: `folder-read-back.patch` (TypeScript only)
Apply with `patch -p1` directly after `remote-delivery.patch`. It needs package A (`⏳️archive-wait`).

**Problem.** An import, or opening another file, gives the document a new origin. An archive of the previous one then counts as another document's and was **loaded over the program's document without a word**: during an import, just after it, and also without any import when the folder received another document while the window held unsaved edits. The other way round, a write already on its way could overwrite an archive the window had not taken.

**Rule.** Edits of the same document merge, as before. An archive that cannot be merged is loaded only when the program holds nothing the folder lacks. The shell keeps the last archive both sides agreed on (as a `Blob`, outside the script heap) and asks the program itself, inside the load lock, to merge it: `ahead` 0 means nothing is unsaved. Otherwise the folder is detached, both documents stay, and the notice `folder-diverged` says so (EN, DE).

| Situation | Result |
| --- | --- |
| same document edited on both sides | merges, then the folder is written |
| other document in the folder, nothing unsaved | loaded, as before |
| other document in the folder, import or edits not yet in the folder | folder detached, both kept |
| archive arrives during an import | waits, then one of the rows above; after ten minutes detached with an error |
| person cancels the load, or merge or load fails | folder detached (**changed**: a later archive used to leave it attached, and the next edit overwrote the folder) |

**Writes.** From the arrival of a foreign archive until it is settled nothing is written; the write is made afterwards. The worker counts foreign archives (`revision`), each write names the last one it knows, and an older one is not performed but answered by `documentArchiveStale`, so the shell writes again. Both are messages between shell and worker of the same bundle: no channel version, no plugin interface.

**Tests on a full copy.** `🧪️folder-read-back` 8 pass (every case also through the law's own reducer), `💾️folder-write-acknowledgment` and `🧪️folder-archive-restore` on the real worker 16 pass, `🧪️folder-archive-persistence` 3, `🧪️attached-document-replacement` 4, `⏳️archive-wait` 5.

**Not proven.** No typecheck, no real folder, no browser. The wiring in `📬️document-event-messages` has no test of its own.

**Remaining gaps.**
- Between the program's answer and its load, input of the person is kept out, but a background job inside the plugin could still change the document. Closing that needs a load command that checks for itself (interface change).
- The worker compares the folder's content and then writes it. Another program writing in between, a few milliseconds, is overwritten. Closing that needs a conditional write at the folder endpoint.
- The wgpu shell loads every foreign folder archive without this check.
