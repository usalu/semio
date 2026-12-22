# Owner A — `artifact_state` / `history_get` / `history_apply` / `conflict_resolve`

Status: code written. **Nothing compiled and nothing tested.** Shared rounds 1 and 2-framework never reached the channel, plugin or MCP crates; round 3 stopped at once with `cannot update the lock file … because --locked was passed` (I changed no `Cargo.toml`). No round has compiled any of this.

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`, `OS/` = `🧰️framework/🛍️products/💻️os/🔨️modules`

## What it does

- `history_get`: every entry (paged), all checkpoints, all lines including the trunk, all history transitions with kind and author, head and revision. `semio://artifact/{id}/history` returns the same body.
- `history_apply`: undo, redo, commitCheckpoint, createAlternative, switchAlternative, checkoutCheckpoint, revertToCommand, setHistoryCommandFilter, **restore**. No undo token. Typed EN/DE reason when nothing changes.
- `artifact_state`: document, config, windowConfigs, children as **decoded JSON**, conflicts, presence, interaction. **`at`** (`{checkpointId}` or `{editOrdinal}`) reads the document at a past point by replay; the head does not move.
- `conflict_resolve`: accept, discard, merge policy.
- Hub documents: the read binds the document itself, the same way `artifact_open` does (this also makes the agent visible in hub presence).

## Decoding

No existing route could decode: the guest codec exports return only DSL/ops text, and `view_get` returns envelopes. One channel addition:

- `AppCommand::ReadState { seq, query }` (tag 51), query = `{part, at?, warm?}`; reply `AppFrame::State { in_reply_to, state }` (tag 35). Same shape as `ConfigCommand` (one byte field), next to owner B's tags 49/50, channel version stays 26.
- Added to: flat encoder/decoder, both paged decoders, the guest (`PluginApp::read_state`), host matches, TypeScript codec, codec fixtures.
- Both paged decoders also lacked tags 25/26 (`SetMergePolicy`, `ResolveConflict`), so `conflict_resolve` would have faulted on a real guest. Added.

**Every plugin must be rebuilt.** An old component refuses these reads, and the facet then says `guest-refused`.

## Undo after a restart

**Folder workspace:** the author is `agent:{principal}@folder`, the same in every session.

**Hub document:** the author is the actor the hub assigns, and the MCP host gives that actor to the plugin guest.
- `session_actor_id` (`🌎️hub/🏗️bootstrap/🔑️access-grants/🧱️types/🦀️.rs`) is HMAC-SHA256 over space id, user id, session kind and device instance (agent: delegation id), each length-prefixed, under a hub-held key.
- **The key is new.** I found no stable server secret to reuse: the admin and space-administration cursor keys are random per process, the local-bootstrap channel key is per transport, password credentials are per user. `HubActorKey::load_or_create` mints 32 bytes of operating-system entropy into `{OS_HUB_DATA}/actor-key` (owner-only on Unix; on Windows it inherits the directory's permissions). Losing or replacing the file renames every actor, so earlier edits stop being undoable. It belongs in the hub backup.
- The directory socket has no space and derives with an empty space id. Share links keep a random actor (`share_actor_id`).
- The MCP host records the actor from the socket's `Session` frame and `rebind_actor` makes the guest author as it. A name the client claims plays no part.

### Decisions
- **Per space.** The same principal is one author across all documents and sessions of a space, and a different, unlinkable one in another space.
- **The device instance stays in the derivation.** Undo is per device.
- **A new delegation is a new principal.** It does not own an older delegation's edits.
- **Client-chosen device id.** A human sign-in sends it; the user id in the derivation comes from the authenticated session record, so it only selects among that account's own actors. Covered by `a_client_chosen_device_never_reaches_another_accounts_actor` (grant route: second account claiming the same device gets another actor).

## Shells (checked by reading; NOT fixed)

- **React: has the same gap.** Plugin instances are opened with `currentPluginRuntimeActor` = `user:{userId}#{shellSessionId}` (`…/🔌️PluginRuntime/🧩️module-loader/🟦️.ts`), and `shellSessionId` is `Math.random` per page load, while the backbone worker rewrites outbound envelopes to the hub actor (`OS/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts`). After a reload the guest's author matches none of its earlier edits. Exception: the browser-actor path already opens the guest with `grant.actorId`.
- **Why not fixed:** the instance exists, with its actor fixed, before the hub socket reports one (`🗄️shell-uri-documents/🔸️open-document`). The MCP mechanism (close and reopen the guest under the hub actor) needs the plugin runtime to reopen an instance under the same handle and the shell to remount its UI surfaces. That is a change to the React instance lifecycle I could not verify without building, so I did not write it. Proposed: a `rebindActor(instanceId, actor)` on the plugin handle, called in `open-document` between `await socketActor` and the backbone binding.
- **WGPU:** instances are opened with actor `local`, but I found no hub document binding in the shell (only `🔬️native-socket-probe`), so no reload case exists there today. It needs the same step when it gains hub documents.

## Redo cleared by a new edit

A store-level reinstate is impossible: the fold accepts `Reinstate` only for entries still on the author's redo stack, and a new edit clears it. `history_apply restore {editId}` instead re-applies the recorded operations as a **new** edit by the caller. It is itself undoable. It refuses with `entry-still-applied` or `entry-without-operations`, and the guest may reject operations that no longer fit the current document.

## Who may author (checked in code, not run)

The hub does not accept a claimed author.
- The socket actor is `hub.v1.<sha256>` of the authenticated principal, minted by the hub: `session_actor_id`, `🌎️hub/🏗️bootstrap/🔑️access-grants/🧱️types/🦀️.rs`.
- A command batch with any other `envelope.actor` is rejected, `socket subject actor mismatch`: `🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs:291`.
- Atomic batches bind every operation to the same actor: `decode_atomic_backbone`, `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:247`.
- Every replica refuses a revert or reinstate whose author did not write the operations: `fold_revert`, `…/📡️replication/🔗️causal/🔀️transition/🔁️fold/🦀️.rs:658`; laws in `…/🔗️causal/🧪️tests/🧫️fixtures/🪪️history-invariants/🔣️.json`.

So `agent:{other principal}@…` cannot undo another's edits through a hub, and no new hub check was needed. Not covered:
- A folder workspace trusts the launch principal; anyone who can write the folder can claim any author.
- `Supersede` (history input editing) may replace or withdraw any author's operation. No MCP history verb emits it.

## Other people's operations on a hub document

**My earlier statement that the MCP host never hands remote operations to the plugin was wrong.** Traced:
- The sync actor emits `DocumentArchiveReplaced` (baseline) and `DocumentBackbone` (each batch) for hub documents. The host queued them in the relay and handed them to the guest before its next command, through the same `Event::Message { source: Backbone }` turn the shell uses. The guest ingests them with `ingest_remote`, which produces merge reports and conflicts.
- So `artifact_state` does show another person's edit (its first guest exchange takes the queue), and `action_prepare` runs on the current document. Commit and rollback deliberately take nothing: they run against the state their prepare saw.

Three real staleness holes, found by the same trace (by reading, not by running), are fixed:
- The queue was drained by whichever guest asked first, so a second guest instance of the same document never saw those batches.
- A guest discarded after a failed turn was reloaded from the baseline and lost every batch since.
- Edits authored by one of this session's guests never reached another one.

`HubRelay` is now a journal since the newest baseline; each guest reads from its own position, a new or restarted guest from the start, and relayed own batches are appended for the other guests.

So conflicts from a real hub reach `conflict_resolve` over this path. The two-author test now delivers the other author's batch into the bound document's relay, which is where the sync actor puts it; the `testkit` seam is gone.

## Checkpoint on another line

It replays in chunks of 256 edits, with progress and cancellation between chunks, in the guest (`advance_document_snapshot`, partial state kept in `CommandHistory::past_replay`, keyed by checkpoint and store generation) and for probe documents. `materialize_document_snapshot` is now that function applied to all edits.

## Approval

| Call | Approval | Why |
|---|---|---|
| `conflict_resolve` `discard` | yes, same gate as `action_invoke` | drops the quarantined change for good |
| `conflict_resolve` `accept`, `mergePolicy` alone | no | accept admits the change; the policy only rules later merges |
| every `history_apply` verb | no, write scope | each adds entries or moves this replica's head; nothing is removed |

## Shell-routed artifacts

The TypeScript codec, route, plugin handle and channel now answer `readHistoryPatch`, `historyVerb`, `readDecodedState`, `readConflictState`, `resolveConflict`, `setMergePolicy` (schema `HistoryCommand`, fixtures `historyCommandCases`, one route test). The unused `readChildState` command was removed.

While doing this I appended to a script in the shared scratchpad that another agent had written under the same name, and running it applied that agent's insertions a second time (`document-reads`, `app-channel`, `handle-contract`, `channel-adapter`, `🐚️channel/🟦️.ts`). I removed the duplicates and checked that each insertion is there once.

## Files

Latest round (actor key, merge choices, journal limit):
- `🌎️hub/🏗️bootstrap/{🔑️access-grants/🧱️types, 🔑️access-grants, 🧠️state, 🦀️.rs}`
- `🌎️hub/🧪️tests/{🧫️fixtures/🙋️principal-actor-v1, 🔬️bin-unit/🧰️testkit/🏗️test-states, 🔬️bin-unit/🧭️open-plan/🔬️unit (+ 🔌️socket-grant-laws, 🧰️plan-fixtures)}`
- `MCP/🏠️workspace/{🤝️hub-relay, 🔀️routing-and-shell-routed, 🧩️artifact-app-frames}`, `MCP/🏠️workspace/🧪️tests/🔬️quick/{📡️hub-relay-and-workspace-guards, 🕰️artifact-history}`

Newest round (hub identity, remote operations, off-line checkpoints):
- `🌎️hub/🏗️bootstrap/🔑️access-grants/{🦀️.rs, 🧱️types/🦀️.rs}`; docstrings in `🏗️bootstrap/🔌️document-socket/🦀️.rs`, `🔐️auth/🤖️agent/🦀️.rs`.
- Hub tests: new fixture `🌎️hub/🧪️tests/🧫️fixtures/🙋️principal-actor-v1/🔣️.json` (values hashed with Python's `hashlib`), two tests in `🔌️socket-grant-laws`, `🧰️plan-fixtures`, `🛣️plan-route-laws`, the open-plan unit imports. `seed_author_token` now uses a fresh device per call, so existing "two sessions are two authors" laws keep two principals.
- `MCP/🏠️workspace/{🤝️hub-relay, 🔀️routing-and-shell-routed, 📨️plugin-artifact-channel/📂️documents-and-backbone, 🛂️gateway-backend/🌐️hub-session-documents, 🛂️gateway-backend/🔬️probe-documents, 🕰️artifact-history, 🧩️artifact-app-frames}`
- `OS/🏪️store/🧩️composition/👥️space-member/📥️lifted/🧾️document/🦀️.rs`, `OS/🔌️plugin/🧵️instance/{🦀️.rs, 🔌️plugin-app-impl, 📜️history/📥️staging/🧱️components}`
- MCP tests: `📡️hub-relay-and-workspace-guards` (journal), `🕰️artifact-history` (relay path, off-line checkpoint, `a_hub_assigned_actor_owns_its_edits_across_restarts`).

Round before (identity, conflicts, progress):
- `🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/🔌️socket-grant-laws/🦀️.rs`: an `agent:…` actor claimed on the socket is rejected.
- `MCP/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs`: two-author conflict test, past-read progress and cancellation test, hub binding and presence tests.
- `MCP/🏠️workspace/🧪️tests/🔬️long/🦀️.rs`: the component history test is `#[ignore]`d with a reason and fails when the component is missing.
- `MCP/🏠️workspace/🕰️artifact-history/🦀️.rs`: chunked checkpoint replay, `presence_value`.
- `MCP/🏠️workspace/🛂️gateway-backend/🔬️probe-documents/🦀️.rs`, `OS/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`: a checkpoint on the current line answers its edit count to a `warm` query and replays from the prefix cache.
- `OS/📺️renderer/…/🌉️agent-artifact-route/🧪️tests/🟦️.test.ts`, `MCP/🏠️workspace/🧪️tests/🧫️fixtures/history-verbs.json`: every history verb dispatches the shell action of the same name; accepted `checkoutCheckpoint` row.

- New: `MCP/🕰️history/🦀️.rs`, `MCP/🏠️workspace/🕰️artifact-history/🦀️.rs`, `MCP/🧬️schema/🕰️history-tool-schemas/🦀️.rs`, tests in `MCP/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/`, fixtures `history-verbs.json`, `history-approval.json`, `MCP/🧬️schema/🧪️tests/🕰️history-tools/`
- MCP changed: `🔀️dispatch` (+ `🔌️channel-port`), `🐚️channel`, `🏠️workspace/{🔀️routing-and-shell-routed, 🧩️artifact-app-frames (+ 🔎️projection), 🗂️guest-document-codec, 🪪️headless-workspace-state, 🤝️hub-relay, 🛂️gateway-backend/{🏗️open-and-discovery, 🌐️hub-session-documents, 🔬️probe-documents}, 🪟️workspace-host, 🧪️tests/🔬️quick, 🧪️tests/🔬️long}`, `🧳️gateway-tools`, `💡️inference/🧰️capability-declarations`, `🗒️core-capabilities`, `🦀️.rs`, `🧬️schema`, `🧪️tests/🔄️end-to-end`, `README.md`
- Channel: `OS/📡️spr/🧵️channel/{📨️app-command, 🎞️app-frame, 🗜️codec, 🧩️command-decode}`
- Guest and store: `OS/🔌️plugin/{⚛️reactor/🔌️app, ⚛️reactor/🏃️runtime/🔄️exchange, 🧵️instance/🔌️plugin-app-impl, 🧵️instance/🪆️children, 🪟️window/🎚️config}`, `OS/🏪️store/{⚙️engine (read_prefix_state), 🧩️composition/🪪️member-facets, 🎲️space-members-macro, 🧪️testing/🎭️doubles}`, `OS/🏃️run/{🎞️media, 🧱️base/🎞️media, 🧠️wasmtime-node-host}`
- TypeScript: `🧰️framework/🔨️modules/{🧾️app-channel, 🪢️wire-contracts, 🤖️mcp/🐚️channel}`, `OS/📺️renderer/…/{🔌️PluginRuntime, 🏛️ShellHost/🌉️agent-artifact-route}`, `OS/🧪️tests/🧾️app-channel-codec`

## Tests to run (all NOT RUN)

Nothing was compiled. Rounds 1 and 2 stopped in third-party crates.

Before them (the export count in `🧾️scope-exports-and-validation` is being fixed by the coordinator):
- `repo run @semio-tech/framework-os-mcp-rs:schema-mirror`. It writes `🔣️.json` and `🟦️.ts` from `semio-os-mcp schemas`, i.e. from `schemas()`, which registers all eight history shapes (read in code). Neither file has them yet.

Then (`C` = `repo cargo --store=shared --configuration=prototype --`):
1. `C check -p semio-os-channel -p semio-plugin-instance-app -p semio-plugin -p semio-os-mcp -p semio-os-mcp-workspace -p semio-hub --all-targets`
2. `C test -p semio-os-channel`
3. `C test -p semio-os-mcp --lib -- history only_a_discard a_discard_approval a_withdrawn_edit past_reads hub_presence a_hub_history a_relay_queues a_relay_keeps a_hub_documents_tail`
4. `C test -p semio-os-mcp --lib`
5. `C test -p semio-os-mcp-dispatch -p semio-os-mcp-schema -p semio-os-mcp-workspace`
6. With the `note` component **rebuilt**: `C test -p semio-os-mcp --lib -- two_authors_conflict a_hub_assigned_actor --ignored`
7. With the `note` component built: `C test -p semio-os-mcp-workspace --lib -- a_plugin_artifact_history --ignored`
8. `C test -p semio-hub --bin os-hub` (the actor derivation touches session, presence, supersession and convergence laws, so the whole binary; fixture `🌎️hub/🧪️tests/🧫️fixtures/🙋️principal-actor-v1`, values computed with Python `hmac`)
9. `C test -p semio-os-store-tests-03 -- quarantine_`
10. `repo run @semio-tech/framework-os-mcp-rs:schema-mirror-check`
11. TypeScript: `MCP/🧬️schema/🧪️tests/🕰️history-tools/🟦️.ts`, the `agent-artifact-route` test, `OS/🧪️tests/🧾️app-channel-codec/🔸️tags-appframe-variant-per/🟦️.ts`, typecheck of `@semio-tech/framework` and `framework-os`
12. `MCP/🧪️tests/🔄️end-to-end/🟦️.ts` (needs a built gateway)


## Reloaded guests: merge choices and journal size

- The relay journal now holds the session's merge choices (`GuestChoice`: policy, conflict resolution) at their place among the deliveries. A fresh guest (reload, failed turn, new actor, changed folder files) takes them again in order; a resolution whose conflict is not there yet is retried after all batches, and one that no longer applies is dropped. They follow every new baseline.
- **Limit: 16 MiB** of delivered bytes (`HUB_JOURNAL_LIMIT_BYTES`). Past it, the next command that brings a guest fully up to date reads that guest's document as the new baseline and drops the deliveries it holds; only the merge policy in force stays. Other guests of the document are reseeded from it.
- The limit is **not** a hard memory bound: with no command running, a hub document keeps collecting other people's batches until the next one.
- Folder documents journal only the choices, a few bytes each.
- Choices live as long as the relay: a new MCP process or a relinked document starts without them.
- Tests: `a_relay_keeps_merge_choices_across_baselines_and_folds_its_journal_past_the_limit` (relay level), and a reload at the end of `two_authors_conflict…`. The fold through a real guest (`read_artifact_pair` as baseline, conflicts and history surviving it) and policy replay into a real guest are not tested.

## Remaining limits

- Nothing here has run. The component tests assume: a second delete of the same note block is held as a conflict under `vigilant`; note's block ids read as `blocks[].id`; the guest writes operation metadata; a guest given a hub actor authors its edits as it.
- No test runs against a live hub: the relay is fed directly, the actor is recorded on it directly, and the hub side is tested at the grant route.
- `at` covers the document only.
- `restore` needs binary operations in the log; test 7 checks it.
- The route test proves the shell dispatches each verb under its name. The argument names match the guest, by reading.
- `presence` gives identity fields only. `interaction` points to `view_get`.
- `history_get.transitions`, `checkpoints` and `alternatives` are complete on every page.
- `read_applied` in `📖️folder-pair/📜️history/🦀️.rs` is unused; left because that file holds others' uncommitted work.
