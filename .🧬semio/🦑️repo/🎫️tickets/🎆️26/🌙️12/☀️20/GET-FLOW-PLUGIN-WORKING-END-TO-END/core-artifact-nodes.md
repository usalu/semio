# Artifact nodes: real path and design (section 5 of `flow-core-design.md`)

## The path in the browser (established from source, not run)

- Guest `effect-request` frames go to `ShardHostEffectBridge` (`🎭️actor/📮️shard-client/🌉️host-effect-bridge`). It answers only through `ShardClientOptions.onHostEffect`. No composition root outside tests passes it (`shard-runtime` only forwards it), so every awaiting host import fails with `no host effect handler installed`.
- What the React shell does answer are the `Effect`s returned by a turn (`ShellHost/⚡️host-effects/applyHostEffects`). A typed request without a wire change already exists there: `Effect::PublishEvent` on `os.on-demand.request`.
- The catalog row of a plugin carries its declared `capabilities`; `📤️export-effects` already gates a host service on them.

## Chosen capability: `os.artifact.request`

A guest publishes one JSON request on topic `os.artifact.request`; the shell answers by dispatching the request's `responseAction` on the same instance with `{requestId, ok, value | error}`. No new `Effect` variant, WIT record or wire codec. Generic for all plugins; schema in `🔌️plugin/🗿️artifact-access/🧬️schema`.

| operation | declared capability needed | acting person |
|---|---|---|
| `list` | `registry-query` | the port lists only what they can see |
| `read` (with `watch`), `unwatch` | `artifact-read` | port refuses `missing-right` |
| `write` (the creates and updates of one run, one transaction) | `artifact-write` | handler asks `port.mayWrite` per mutation |

The operations themselves are a port (`ArtifactAccessPortV1`, a `ShellHostPortsV1` member). Absent port means absent capability (the rule of that file), answered as `unavailable`. The port contract demands idempotency per `mutationId` and lists and reads only what the acting person can see.

## What the shell cannot do today

Sending a typed mutation **with a given mutation id** has no route: a guest action mints its own ids, and a `MutationEnvelope` written past the guest would need a diff only the guest can compute. Listing and reading a space's closed artifacts needs hub document sessions. So no concrete port is installed by this work.

## Domain module `🌊️flow/🔗️artifact-nodes`

Pure, schema first, JSON values: node ports from descriptors, reference values, intents, reconciler, last-applied events and their fold, cycle refusal, `outputAction` / `outputExport` requests.

- **Slot** = (node, item path). State per slot is the fold of `sent`, `applied`, `failed`, `released`.
- `sent` is recorded **before** the request leaves. A pending mutation that is not in flight was lost and is sent again with the same id.
- **Mutation id** = first 32 hex of SHA-256 over canonical JSON of `[documentId, node, item, target, inputHash, sequence]`; `sequence` counts the slot's `sent` events. `sequence` is added to the inputs named by the design: without it the change A → B → A repeats the first id and the event log drops the third write.
- **Create id** excludes the inputs (`[documentId, node, item, "create", kind, generation]`), so collaborators and lost answers never make two artifacts. A `duplicate` answer records the input hash as unknown, so the next run updates it.
- One mutation in flight per slot: newer live values wait, the latest wins.
- Failures (`missing-right`, `target-deleted`, `conflict`, `invalid`, `unavailable`) stay at the node and are not retried for unchanged inputs unless the node is run explicitly; `missing-right` and `unavailable` live only in the device's ephemeral context, so a reload also retries them.
- Vanished items are reported as orphans and never removed; `release` is the explicit action.
- **Cycle**: wires plus a virtual edge from each write node to every read node of its target; write nodes on a cycle are refused.
- Canonical JSON: keys sorted by UTF-8 bytes, integers as digits, other numbers as `~` plus the 16 hex digits of the IEEE-754 bits, so Rust and TypeScript agree.
- `settle` turns the host's answers into `applied` / `failed` events. `missing-right` and `unavailable` are never recorded: they concern one person, and a recorded refusal would block collaborators who have the right. A send without an answer stays pending.

## What the UI needs (assigned separately)

- Ports per node from `ports()` (ids, types, English and German labels); `artifact.read` has a list of opened fields, `artifact.update` a chosen mutation.
- A picker of the space's artifacts (`list`), a kind chooser and a mutation chooser.
- Per node and item: `manual` button, holds (`in-flight`, `manual`), error codes (`missing-right`, `target-deleted`, `conflict`, `invalid`, `unavailable`, `cycle`) as translated text, orphaned artifacts with an explicit release action.
- A run button on `outputAction` and `outputExport`.

## Open wiring

1. A concrete `ArtifactAccessPortV1` in a composition root, including a route that applies a mutation under a given id.
2. The manifest capabilities `registry-query`, `artifact-read`, `artifact-write` on the Flow plugin (not granted until a node exists).
3. Operators `artifact.read/create/update` in the neural registry, evaluating to intents.
4. Flow document mutation storing the four events; host loop after a settled evaluation: cycle check, `reconcile`, record, publish `write`, `settle`.
5. Flow command for the output buttons emitting `downloadMediaExport` / the action.
6. Native host: nothing answers `os.artifact.request`; `artifact-read`/`artifact-write`/`registry-query` imports are unchanged.

## Host side: additive contract changes (written, not yet run)

- Request `write` takes `progress: true`; the host then answers `{requestId, ok: true, progress: {done, total}}` before the final `value`. Without it there is exactly one answer.
- New request `{op: "cancel", cancelId: <requestId of a write>}` (capability `artifact-write`), answered `value: null`. The cancelled write stops at its next step and lists only what it handled; the rest stays pending.
- A refusal may carry `error.reason`. A per-write answer may carry `reason`.
- `list` entries: `{artifact: <reference, pin "live">, name, writable}`.
- `write` entry for `update`: the applied payload is `{...inputs, mutation}`, the JSON of the target document's mutation enum (`tag = "mutation"`, camelCase).
- One transaction **per mutation id** (transaction id = mutation id, tool `os.artifact`), not one per run; each is undoable by itself. A repeated id answers `duplicate: true`. Two collaborators sending the same id before they have synced can still produce two events.
- Browser host: open documents and the documents of the local catalog (space id `local`) are listed, read, watched, updated and described; a closed one is first opened in the background. Closed artifacts of a hub space are opened in a hub session (below).
- `create` makes a kept local document of the kind (needs a data folder, else `unavailable` / `no-data-folder`; unknown kind `unavailable` / `kind`). The answer carries the new `artifactId`; a repeated `mutationId` answers it again with `duplicate: true` (remembered on this device only). Optional `mutation` + `inputs` are its initial content.
- One `update` applied by two collaborators before they sync is one event: the edit a requested transaction records is named `os.artifact/<mutationId>` on every replica.
- Native host: the port exists, the shell lends it no bridge yet, so a permitted request answers `unavailable`.
- Wiring items 1, 2 and 5 of the list above are done in the browser; item 6 is answered as described here.


## `describe` (additive op, shape fixed for the Flow side)

Request (exactly one of `artifact` / `kind`):

```json
{ "requestId": "r", "responseAction": "a", "op": "describe", "artifact": { "$schema": "artifact", "spaceId": "local", "artifactId": "d1", "kind": "s.note.note", "pin": "live" } }
{ "requestId": "r", "responseAction": "a", "op": "describe", "kind": "s.note.note" }
```

Capability: `artifact-read` for `artifact`, `artifact-write` (the right to create) for `kind`. Answer `{requestId, ok: true, value}`:

```json
{ "kind": "s.note.note", "title": "Note",
  "members": [{ "name": "blocks", "type": "array" }],
  "initial": [],
  "mutations": [{ "id": "delete-block", "label": { "en": "Delete Block" }, "args": [{ "id": "id", "label": { "en": "Block", "de": "Block" }, "schema": { "kind": "string" }, "required": true }] }] }
```

- `members`: properties of the declared snapshot schema; `type` is `string` `number` `integer` `boolean` `object` `array`, or `any` when the schema states none.
- `mutations[].id`: the leaf's semantic kind. Send it as `write.mutation` with the arguments as `write.inputs`.
- `mutations[].args`: the manifest's `ActionArgDef` rows from the leaf payload schema, unchanged (`label` is the manifest's localized label, `schema.kind` types it, `default` when declared). A mutation whose schema declares no editable inputs has `args: []`.
- `mutations[].label`: `en` is the leaf's declared `displayName`. No leaf declares a German name today, so `de` is absent.
- `initial`: `{name, type, mutation, argument}` for each snapshot member declared `x-semio-create` (note: `title`; drawing: `artboard`; every other kind: `[]`). A `create` takes either `mutation` + `inputs`, or plain `inputs` keyed by these names, each applied as transaction `<mutationId>/<name>`; an undeclared name answers `invalid` / `unknown-input:<name>`.
- Refusals: `capability`, `unavailable` with reason `closed` `kind` `program` `archive` `no-data-folder`.

## Create identity, labels and residency

- **Create identity**: the document is `artifact-<first 32 hex of SHA-256(spaceId NUL mutationId)>` (`spaceId` = `local`). Every replica running one create gets this id, and its edits are named `os.artifact/<mutationId>`, so they deduplicate. A create whose document exists answers `duplicate: true`. Nothing is kept in `localStorage`. The guest takes the id through a transaction prepare with mutation id `application/vnd.semio.document-identity`, accepted only while the document has no edit (`transaction.identity-claimed` otherwise).
- **Labels**: `mutations[].label` is `{en, de}` where the payload schema declares root `x-semio-ui.label`, else `{en: displayName}`. Declared for all leaf mutations of `s.note.note` and `s.draw.drawing`. `s.flow.flow` has no per-leaf payload schemas, so no labels yet.
- **Residency**: at most 4 background-opened programs stay, least recently used leaving first; never one that is watched, serving a request, holding an unstored change, or taken over by the person.
- **Native host**: still no port (`None`). `ProgramBridgeEntry` has no decoded-state read, so `read` and `describe` have nothing to call, and the Rust port trait is synchronous while the bridge is async. Order of work: add the decoded-state read to the program bridge, make `ArtifactAccessPortV1` async, then port `🗿️artifact-access-port` over the shared fixtures.

## Creatable kinds (additive)

- Request `{ "op": "kinds" }`, capability `registry-query`. Answer: the artifact kinds that can be created, ascending, as strings.
- A kind can be created when an app of it is not a viewer and persists an artifact schema (`io.artifactSchema`), and the host has a data folder. Every other kind is left out; `describe` of one refuses with reason `kind`.
- Loaded plugins answer from their manifests. Unloaded ones answer from the catalog row `on-artifact-create:<kind>`, which the registry derives from the plugin descriptor (`descriptorCreatableArtifactKinds`). The catalog has to be regenerated once for the rows to exist.
- `describe {kind}` and a create load the owning plugin first (`installPlugin`). A plugin that does not load refuses with reason `program`.
- The Flow create node asks `kinds` next to `list` and offers exactly that answer, so an empty space offers every creatable kind.
- Closed documents are listed from the local catalog alone: kind and writability come from the surface id (`<dialect>#<role>`). The plugin loads only when the document is read, described or written.

## Hub sessions, native port and composed children (2026-12-23, night)

### Closed artifacts of a hub space

- `write` rows of an update carry `spaceId` and `kind`. `read`, `describe` and `write` accept `progress: true`; the host then sends `{progress: {done, total, phase: "opening"}}` while it opens a session. A refusal carries `error.reason`, a write row `reason`: `offline`, `signed-out`, `session`, `program`, `kind`, `closed`, `no-data-folder`, `archive`.
- A closed hub artifact is opened as a background program with a hub document session (the same `openDocument` route the space index uses, `predecessorClientInstanceId: null`, so it never takes over a session the person holds). A space known to be read-only opens the viewer, and a write then answers `missing-right`.
- Release: a hub session is held only by a running request or a watch, and until the hub has acknowledged every change made through it. Then it is closed at once. Local background programs keep the resident limit of 4.
- Cancel: `unwatch` of a read and `cancel` of a write abort an opening; the late session is released; a withdrawn read answers nothing. Watches of a requester that no longer runs are swept (`sweepArtifactWatchesV1`).
- Short connection loss: an `offline` opening is retried after 0.5, 1, 2 and 4 s. A change made through an open session is in the program's log and the worker's queue at once; `publish` waits up to 5 s for the hub and the answer is "applied" either way, with the session held until the acknowledgement.
- Idempotency: the mutation id is the transaction id, as before. A retry answers `duplicate: true`.
- Flow: the node shows "Opening the artifact — cancel" or "Opening to write n/m — cancel", and the refusal text names the reason (English and German). "Load artifacts" starts the watches again.

### Composed documents (child leaves)

- Address of a child: its slot, or `slot:childId` when the slot holds several.
- `describe` lists each child's snapshot members, creatable members and mutations as `<address>/<name>`. `read` content gets the same member names beside the parent's own. A flow therefore offers `content/set-node-param` and can open `content/nodes`. Nothing on the Flow side is special to `s.flow.flow`.
- The read revision is extended by a digest of the children, so watches fire on a child-only change.
- Write: a value transaction whose `mutation` is `<address>/<kind>` becomes one `ChildEmit`, committed as a group under the mutation id. It carries the transaction reference (one undo step, same edit name on every replica), and a member log that already holds the id answers `transaction.already-applied`.
- `ReferenceSpaceMember` gained `mutation_vocabulary`, `op_of_payload` and `holds_transaction` (blanket impl, `NoMembers`, both member macros, the test double).
- Only direct children. A pinned (checkpoint) read carries no child members.

### Native port

- New crate `semio-os-artifact-access` (`🔌️plugin/🗿️artifact-access`): the answerer, now async and answering through a callback, and `port` (`NativeArtifactPortV1<B: ArtifactBridgeV1>`), a port of the browser port with the same shared fixtures. Releases that the browser does on events happen on `trim()`, watch updates on `changes()`, dead requesters on `release_owners()`.
- Not done: `ArtifactBridgeV1` for the wgpu shell (the `ProgramBridgeEntry` methods `read_decoded_state` and `prepare_owner_transaction`, the split of the kept-open and native-save paths, the drain queue). The shell passes no port, so a native request still answers `unavailable`.

### Not done

- `list` does not offer closed artifacts of a hub space; a flow reaches one through a reference picked while it was open.
- Nothing ran live: no component was described or started.

### What ran (hub sessions, native port, composed children)

| Check | Result |
|---|---|
| browser port `🗿️artifact-access-port` (bun) | 39 pass |
| answerer TS `🔌️plugin/🗿️artifact-access` (bun) | 29 pass |
| shell bridge `⚡️host-effects/…/🌉️bridge` (bun) | 16 pass |
| `🔗️artifact-nodes` TS oracle (bun) | 110 pass |
| `cargo test -p semio-os-artifact-access` (answerer and native port) | 10 pass; `#[allow(async_fn_in_trait)]` added afterwards, not recompiled |
| `cargo test -p semio-os-flow-artifact-nodes` | 13 pass |
| `tsc` over the files touched here | none of the reported errors comes from a changed line; the project has errors elsewhere, and one test-file error set of this work was fixed and only re-run with bun |

Written, not compiled:

- `ReferenceSpaceMember` additions in `semio-os-kernel` (store), both member macros and the test double.
- Plugin SDK: `describe` of composed children, the composed value transaction, `commit_transaction_group` with the transaction reference, and the two description tests.
- Flow editor: `reason` on the answer, reason texts, opening rows, `cancel-read`, and its test call sites.
- wgpu shell: dependency on `semio-os-artifact-access` and the changed call.
- The hub session was tested against fakes only. No hub, browser or component ran.

## Row 13 follow-up (2026-12-23)

Done:
- A create or update whose target is the flow's own document is refused at the node as `cycle` (`cycles::refused(own, …)`, shared fixture "a flow never writes its own document"). TS oracle run, Rust not run.
- A create node with no creatable kind says so and offers to load again. "Load artifacts" asks `kinds` again, so a plugin installed later appears after one press, not by itself. TS oracle run.
- An `unavailable` target says "open it once, then run again" in both languages. No "open" button: the guest does not receive the host's `reason` (`closed` cannot be told apart) and has no effect that opens a hub artifact by reference.

Not done:
- Mutation schemas for `s.flow.flow`: the parent vocabulary is uninhabited by design (`✳️any/🧬️schema/🧬️mutations`, design §20.15); every flow edit is a leaf of the composed `content` child. Editing a flow from a flow needs the port and `describe` to address a composed child's leaves. That is a contract decision, not a schema file.
- Live preview for text, minimum, maximum and step fields, and literals for action arguments (the content node regenerates params from `Widget`, so literals need a `Widget` schema change).
