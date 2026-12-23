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
- **The key is new.** I found no stable server secret to reuse: the admin and space-administration cursor keys are random per process, the local-bootstrap channel key is per transport, password credentials are per user. `HubActorKey::load_or_create` mints 32 bytes of operating-system entropy into `{OS_HUB_DATA}/actor-key` (owner-only on Unix; on Windows it inherits the directory's permissions). Losing or replacing the file renames every actor, so earlier edits stop being undoable. **It belongs in the hub backup** (accepted by the coordinator; documented in `🌎️hub/README.md`, data-root layout and backup sections).
- The directory socket has no space and derives with an empty space id. Share links keep a random actor (`share_actor_id`).
- The MCP host records the actor from the socket's `Session` frame and `rebind_actor` makes the guest author as it. A name the client claims plays no part.

### Decisions
- **Per space.** The same principal is one author across all documents and sessions of a space, and a different, unlinkable one in another space.
- **The device instance stays in the derivation.** Undo is per device.
- **A new delegation is a new principal.** It does not own an older delegation's edits.
- **Client-chosen device id.** A human sign-in sends it; the user id in the derivation comes from the authenticated session record, so it only selects among that account's own actors. Covered by `a_client_chosen_device_never_reaches_another_accounts_actor` (grant route: second account claiming the same device gets another actor).

## Shells: assign first, open then

- **React (written, not compiled or run).** A hub document's instance now authors as the hub actor. `openDocument` keeps the shown instance sealed (read-only) with an EN/DE "connecting" notice until the socket reports the actor, then opens a new instance under it (`createApp(appId, actor)`), binds the document to that one and only then swaps the session and retires the old instance. A failed opening drops the new one and unseals the old. View state is carried and the layout is not touched. A folder-local document shared later goes through the same call. Surface and role switches create their instance with the document's known actor. Module: `🏛️ShellHost/🪪️hub-actor` (fixture, schema, Ajv-checked Bun test).
- A focused spawned program window without a prepared target reopens too: its space-panel entry takes the new instance, and `SpawnedWorkspaceStoreV1.rekey` hands over its layout, mode and active window before the old instance is retired. Fixture rows and tests in `🪪️hub-actor` cover the panel rebinding and the handover; the wiring in `openDocument` itself has no test.
- Untested in a real shell: retiring the old instance while its UI surfaces are mounted, and anything that captured the old `instanceId` (for example a pending artifact-creation owner). This needs a live run.
- **WGPU:** no hub document binding in the shell (only `🔬️native-socket-probe`), so there is nothing to fix today.

## Composed members for inference (owner E's note)

- `artifact_children` now reads members from the instance that holds the document, for every kind: a shell-owned one asks the shell (`readChildHeads`, new shell-channel command and `childHeads` reply in Rust and TypeScript, answered by the agent artifact route through `readAppChildHeads`); a hub or folder document nobody has touched is first bound into a guest, the way `artifact_state` does. Probes and documents of no installed program have none. After members are read the pair is read again, so both come from the same guest.
- A binding that fails here still yields no members (the guest then refuses with `child-missing`); an error from the member read itself is returned.
- Tests: fixture `MCP/🐚️channel/🧪️tests/🧫️fixtures/🪆️child-heads` (Rust decode, Bun test with `Buffer` base64); ignored component test `members_of_an_untouched_folder_document_are_read_from_a_guest_bound_for_it`. **Not tested with a document that really has members**, nor with a live hub or shell.

## Current state, current DSL

`ReadDocument` answers the genesis pack and the log, so the `document` facet used to show the genesis DSL next to the current `json`. Now `json` and `dsl` both come from `ReadState`: `part: "dsl"` (new, next to owner E's `part: "pack"`) prints the head, or `at`, with the kind's reference DSL printer. A kind without one, and probe documents, answer `dslReason` `kind-without-dsl`. `genesisDsl` is gone; `ops` is the log. A past point off the current line is now replayed once for `json` and `dsl`.

## Merge policy after a new MCP process (done, not run)

`conflict_resolve` keeps the chosen policy as local-only host state in `~/.semio/agent/merge-policy/<sha256(space, 0, document)>.json` (`MCP/🏠️workspace/🗳️merge-policy`, schema and fixture; Python `hashlib` oracle for the names). A session relay opened for a folder or hub document records it first, so every guest takes it before anything delivered. Accept or discard decisions are not kept there, and a shell-owned document's policy is the shell's.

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

Latest round (React hub actor, members, hub README):
- `🌎️hub/README.md`
- `OS/📺️renderer/…/🏛️ShellHost/{🪪️hub-actor (new), 🗄️shell-uri-documents (+ 🔸️open-document), 🛫️spawned-session/{🟠️switch-plugin-app, 👁️switch-spawned-role}, 🔒️identity-document-ports/🧰️identity-port-types, 🌉️agent-artifact-route}`, `…/🔌️PluginRuntime/{🧷️handle-contract, 🧩️module-loader, 🔗️channel-adapter}`
- `🧰️framework/🔨️modules/{🎠️kernel/🪝️plugin-wasm-handle, 🤖️mcp/🐚️channel}`
- `MCP/{🐚️channel, 🔀️dispatch, 🏠️workspace/🛂️gateway-backend/🔌️plugin-activation-and-bindings, 🏠️workspace/🕰️artifact-history}` and their tests

Round before (actor key, merge choices, journal limit):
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
13. `repo test-file` on `…/🏛️ShellHost/🪪️hub-actor/🧪️tests/🟦️.test.ts` and `MCP/🐚️channel/🧪️tests/🧫️fixtures/🪆️child-heads/🟦️.test.ts`; typecheck of `@semio-tech/framework` and `framework-os` (covers the React changes)
14. `C test -p semio-os-mcp --lib -- a_shells_owned_members` and, with `note` built, `members_of_an_untouched --ignored`
15. `C test -p semio-os-mcp --lib -- a_kept_merge_policy two_authors_conflict` (the second needs `note`); `history_verbs` covers `dslReason`, `members_of_an_untouched --ignored` covers `dsl`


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

## Hub crates compile task

Finding: the missing counterparts were never committed (history, `.cache/f/lost`, conflict journal checked). Callers came with `a4148354808d`: half-finished features, so they were finished, not removed.

Finished (framework): `OperationContext::check_wait`; `semio_plugin_host::RuntimeActorId` export; `GuestRelayWakeDriver::set_progress_observer`; `ChildSlotDeclaration` + `PluginManifest.child_slots` (+ descriptor validator in TS, all manifest literals, one of them in an MCP test); `ArtifactCodec::original_query` + `query_original_from_pair`; `CommandBatch::share_envelopes` (`SharedEnvelopes`); DB payload source across backends and `pair_blobs` helpers (by a sub-agent, neo4j returns `Unimplemented`).
Hub: document-routes type errors (guard lifetimes, owned guard in query evidence, `owns_state`/`owns_live`, dependency), committer import, `receive_http_blob_upload` export, stale GIS tests, two missing `PackageDescriptor` fields, one vcs xlsx literal.

Verified: only the plain-Cargo checks up to the last one that stopped in `semio-hub-document-routes`/`pair-blob-routes`. Everything edited after that is NOT compiled. DB: the sub-agent ran the memory `source` tests (3/3) before later concurrent edits; fs/log/sqlite source tests, hub `blob_` tests and all requested hub tests were not run. No linked codec implements an original query (all `None`); no unit test added yet for `set_progress_observer`, `share_envelopes`, `query_original_from_pair`, child-slot rows from builders.

Test lines for the central round:
- `cargo test --offline --no-fail-fast --manifest-path 🌎️hub/Cargo.toml -p semio-hub-inference-laws -p semio-hub-gis`
- `cargo test --offline --no-fail-fast --manifest-path 🌎️hub/Cargo.toml -p semio-hub --bin os-hub`
- `cargo test --offline --no-fail-fast --manifest-path 🌎️hub/Cargo.toml -p semio-hub-ledgers --lib blob_`

## Merge with g1-m15 (hub actor reopening)

One version: g1-m15's archive-transfer core plus the spawned-window support (`hubActorSpawnedEntryV1`, `rebindSpawnedInstanceV1`, `onScreen` in open-document). One fixture, `ShellHost/🪪️hub-actor/🧪️tests/🧫️fixtures/🔣️.json` (their reopening cases + the spawned cases), described by `🧬️schema/🔣️.json`; the second fixture file was removed (its reopening cases are covered by theirs). Native Bun: hub-actor 12/12, the four neighbouring ShellHost test folders 19/19. Not type-checked, not run in a browser. No other file of this area was replaced today in `.cache/f/lost`.

## Open points closed without builds (none of the Rust below is compiled)

- Tests: `child-slot` (manifest, shared fixture with the TS test), `shared_envelopes_outlive_the_batch_without_a_copy`, `original_queries_answer_only_for_resolving_kinds_and_within_budget`, `..._counts_only_accepted_returns_for_its_observer`; `check_wait` and `pair_blobs` already had laws. The TS child-slot test fails at its first line: the committed stdio-pdf component descriptor has an unsupported `appChannelVersion` (stale generated file).
- Original queries for linked codecs: not implemented. No linked kind holds an authored original link and no MCP tool asks for one; the existing answer `OriginalMissing {link_known:false}` is a code, the guest words it.
- `history_get_lists_a_hub_approved_edit_under_its_approver` (ignored: needs the `note` component).
- Live hub: `hub/🧪️tests/🕰️gateway-history-process`, called from the GIS map process scenario after approval (two MCP actors: history, foreign-author undo refusal, undo, redo). No live conflict: two connected processes cannot be made to write unseen on demand.

- Round 28 hub check stopped before any hub crate: two signatures merged into one at `os/🔨️modules/🏪️store/📦️codec/🏭️factory/📥️lifted/🏪️store/🦀️.rs:350` (`store_from_pair`), and three `DslField` conflicts in `semio-framework-mesh-model`. Neither is mine; not edited.

## Replica g1-m14 (stopped; belongs to session 938be06a-stuck-replica)

- The 762 "incoming" are puts of paths never shared (units/sealed 630, .git/** 110, old ticket files, 2 stray root files): a permanent residue, not what keeps files away; cursors advance and applies still happen.
- Nothing published since 05:58, when the native daemon (pid 65437) started by handover; edits are logged `held-back`. Likely a gate in `publish_pass` (blocked, register lag or publish ground); not confirmed.
- The 19 wfc paths of missing.txt have no event in the newest snapshot or any journal (their author, g1-m20, published only files referring to them); no `set-roof-type-of` event in g1-m15's journal. Nothing was copied or written.
- `T/fetch-missing.py` (new): list mode ran only for those 19 paths (no rows); `--all` was stopped before it finished, and no entry has been checked by hand.
- scene/🔤️text-overlay (mount and exports in 🎬️scenes/🖼️plane/🦀️.rs and scene 📦️packages/🦀️rust/🦀️.rs) taken out on 22 December until its author publishes the module; put back when the file arrives.

## Round 54 failing core tests

Fixed (live and copy, not rebuilt): race of `process_isolated_law` child logs (microsecond nonce); stale child law name in the WAL writer lock test; `recorder_host_detects_genuine_overlap…` still sent `ReadDocument`; `native-cargo.sh` now sets `SEMIO_TEST_ARTIFACT_DIR` (storage log 11/11 and sqlite reopen pass with it, run from the built binaries).
Documented only: inference `original_*` (9, author still reworking: live `🏁️driver`/`🧮️cursor` changed 15:26, `demand`/`limit`); channel archive decode (2, sources unchanged since 20 December, admission behaviour of a dependency moved); sqlite writer lock law expects a `sqlite` row no version of the remote-guard fixture has; shell fixtures hold `280` where the state serialises `f32` `280.0` (2).
MCP inferences go to the hub and use none of these.
Open: `semio-os-store-tests-03` (15+ failures, appeared while triaging): batch publication never reaches its receipt, presence/transient close fails with "factory admission requires its original invocation". The frozen copy differs from live in 60+ store files (authors g1-m18/g1-m20 still publishing), so it was not fixed; batched publication is product behaviour, re-run after the next freeze.
