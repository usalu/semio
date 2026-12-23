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
- Browser host: open documents and the documents of the local catalog (space id `local`) are listed, read, watched, updated and described; a closed one is first opened in the background. Closed artifacts of a hub space that are not in the local catalog answer `unavailable` / `closed`.
- `create` makes a kept local document of the kind (needs a data folder, else `unavailable` / `no-data-folder`; unknown kind `unavailable` / `kind`). The answer carries the new `artifactId`; a repeated `mutationId` answers it again with `duplicate: true` (remembered on this device only). Optional `mutation` + `inputs` are its initial content.
- One `update` applied by two collaborators before they sync is one event: the edit a requested transaction records is named `os.artifact/<mutationId>` on every replica.
- Native host: the answerer exists, no port is installed (`unavailable`).
- Native host: same schema and fixtures, no concrete port yet, so a permitted request answers `unavailable`.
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

## Native port (design, no code yet; write after the shell crate compiles)

`E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `W` = `E/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`, `X` = `🔨️modules/🔌️plugin/🗿️artifact-access`.

### 1. Answerer (`X/🦀️.rs`, `X/🧪️tests/🦀️.rs`)

The port becomes async and is used generically, never as `dyn`; answers leave at once through `reply`, so progress is visible.

```rust
pub trait ArtifactAccessPortV1 {
    async fn kinds(&mut self) -> Result<DslValue, ArtifactRefusalV1>;
    async fn list(&mut self, space_id: Option<&str>) -> Result<DslValue, ArtifactRefusalV1>;
    async fn describe(&mut self, artifact: Option<&DslValue>, kind: Option<&str>) -> Result<DslValue, ArtifactRefusalV1>;
    async fn read(&mut self, artifact: &DslValue, watch: Option<&str>, action: &str, request_id: &str) -> Result<DslValue, ArtifactRefusalV1>;
    fn stop(&mut self, key: &str);
    fn may_write(&mut self, write: &DslValue) -> bool;
    async fn write(&mut self, write: &DslValue) -> DslValue;
}
pub async fn answer_artifact_request_v1<P: ArtifactAccessPortV1>(payload: &[u8], owner: &str, capabilities: &[String], port: Option<&mut P>, reply: &mut impl FnMut(ArtifactReplyV1) -> bool, cancelled: &impl Fn(&str) -> bool)
```

`write` takes one entry and answers its row; the answerer loops, checks `cancelled(key)` before each, and sends progress after each.

### 2. Program bridge (`E/🌉️ProgramBridge/🎯️targets/🧊️wgpu`)

New `ProgramBridgeEntry` methods (`🌉️program-bridge-entry/🦀️.rs`), each with a `Wasm` arm in `🧳️wasm-program-exchange` and a `Js` arm calling the existing handle function:

```rust
pub async fn read_decoded_state(&self, instance: u32, query: &[u8]) -> Result<Vec<u8>, ProgramFault>;            // AppCommand::ReadState -> AppFrame::State; Js "readDecodedState"
pub async fn prepare_owner_transaction(&self, instance: u32, txn: &str, mutation_id: &str, payload: &[u8]) -> Result<Vec<u8>, ProgramFault>; // TransactionPrepare with mutation_id/payload, empty plan; answers the rejection bytes; Js "transactionPrepare"
```

Commit and rollback reuse `transaction_turn`. A `plugin_artifact_create_activations()` table joins `plugin_artifact_kind_activations()`, generated from the `on-artifact-create:` catalog rows.

### 3. Port (`W/🗿️artifact-access-port/🦀️.rs`, its own crate or a module of the shell crate)

A port of `🏛️ShellHost/🗿️artifact-access-port/🟦️.ts`, tested first against that folder's `🧫️fixtures/🔣️.json` with a fake bridge.

```rust
pub struct ArtifactInstanceV1 { pub plugin_id: String, pub instance: u32, pub app_id: String, pub kind: String, pub name: String, pub space_id: String, pub writable: bool }
pub struct ArtifactClosedV1 { pub document_id: String, pub kind: String, pub name: String, pub space_id: String, pub writable: bool }
pub struct ArtifactWatchV1 { pub instance: ArtifactInstanceV1, pub artifact: DslValue, pub revision: u64, pub action: String, pub request_id: String }
#[derive(Default)]
pub struct ArtifactAccessStateV1 { resident: Vec<(String, ArtifactInstanceV1, bool)>, watches: BTreeMap<String, ArtifactWatchV1>, cancelled: BTreeSet<String> }
pub trait ArtifactBridgeV1 {
    fn instances(&self) -> Vec<ArtifactInstanceV1>;
    fn closed(&self) -> Vec<ArtifactClosedV1>;
    fn creatable(&self) -> Vec<String>;
    fn title(&self, kind: &str) -> String;
    async fn open(&mut self, document_id: &str) -> Result<ArtifactInstanceV1, &'static str>;
    async fn spawn(&mut self, kind: &str, name: &str) -> Result<ArtifactInstanceV1, &'static str>;
    async fn keep(&mut self, instance: &ArtifactInstanceV1) -> Result<(), String>;
    async fn release(&mut self, instance: &ArtifactInstanceV1);
    async fn identity(&self, instance: &ArtifactInstanceV1) -> Option<(String, u64)>;
    async fn content(&self, instance: &ArtifactInstanceV1, checkpoint: Option<&str>) -> Result<DslValue, String>;
    async fn description(&self, instance: &ArtifactInstanceV1) -> Result<DslValue, String>;
    async fn claim(&mut self, instance: &ArtifactInstanceV1, document_id: &str) -> Option<String>;
    async fn apply(&mut self, instance: &ArtifactInstanceV1, txn: &str, mutation: &DslValue) -> Option<String>;
    async fn publish(&mut self, instance: &ArtifactInstanceV1) -> Result<(), String>;
}
```

`release` also serves as `discard`. SHA-256 for the create identity comes from the framework's own digest.

### 4. Shell bridge (`ArtifactBridgeV1 for ShellState`)

| Method | Call site |
|---|---|
| `instances` | `self.docs.session`, the app sessions of `self.windows`, the port's `resident` |
| `closed` | `local_catalog_read()` (`W/⏪️history/📎️local-folders`, to be `pub`); kind and `writable` from `surface.app_id` (`<dialect>#<role>`); no install |
| `creatable`, `spawn` | manifests of `self.plugins.plugins` plus the create table; `self.plugins.install_plugin`, then `ProgramBridgeEntry::create_app`; data folder = `native_local_documents()` |
| `open` | `install_plugin`, then the folder-archive reopen of `open_kept_file` (`🗂️kept-open.rs`) into a fresh instance that is not mounted in a window |
| `keep` | `read_app_document_archive`, the folder writer of `finish_native_open`, `record_local_document` |
| `release` | `destroy_app` |
| `identity` / `content` / `description` | `read_app_document_identity`, `read_decoded_state` with `{"part":"document"}`, `{"part":"schema","kind":…}` |
| `claim` / `apply` | `prepare_owner_transaction`, `transaction_turn` Commit or Rollback |
| `publish` | archive write as in `keep`, then `refresh_history_snapshot` when the instance is the mounted one |

`open` and `keep` are the two that need the shell crate to compile: the kept-open and native-save paths mount into a window today and must be split into "load or write" and "mount".

### 5. Drain (`W`)

- `⚙️settings-and-dock-persistence/🦀️.rs`, the `PublishEvent` arm: replace the call by a push to `self.plugins.pending_artifact_requests: Vec<PendingArtifactRequest { controller_id: String, owner: Option<(String, u32)>, payload: Vec<u8> }>`; a `cancel` request inserts into `cancelled` right there, so it overtakes a running write.
- `🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs` `drain_deferred_actions`: take the queue next to `pending_extension_invocations`, await the answerer, push each reply onto `settle.deferred_actions` (`push_owned` with the owner); include the queue in both `parked` tests.
- After the round: for each watch compare `identity` with `revision` and reply with a new snapshot; drop watches and `cancelled` entries of closed instances.

### Order

1. Answerer signature and its tests. 2. Bridge methods and the create table. 3. Port against the shared fixtures. 4. `ShellState` bridge: `closed`, `creatable`, `identity`, `content`, `description`, `apply`; then `spawn`, `claim`, `keep`, `open`, `release`. 5. Drain and watches. 6. Delete the `None` call and the two "Native host: no port" lines above.

## Row 13 follow-up (2026-12-23)

Done:
- A create or update whose target is the flow's own document is refused at the node as `cycle` (`cycles::refused(own, …)`, shared fixture "a flow never writes its own document"). TS oracle run, Rust not run.
- A create node with no creatable kind says so and offers to load again. "Load artifacts" asks `kinds` again, so a plugin installed later appears after one press, not by itself. TS oracle run.
- An `unavailable` target says "open it once, then run again" in both languages. No "open" button: the guest does not receive the host's `reason` (`closed` cannot be told apart) and has no effect that opens a hub artifact by reference.

Not done:
- Native port: steps 1 to 6 of "Native port" above stand unchanged. It needs the shell crate compiled between steps (kept-open and native-save paths have to be split into load/write and mount), which this pass could not do.
- Closed hub-space artifacts (read/update without opening): needs hub document sessions in the port.
- Mutation schemas for `s.flow.flow`: the parent vocabulary is uninhabited by design (`✳️any/🧬️schema/🧬️mutations`, design §20.15); every flow edit is a leaf of the composed `content` child. Editing a flow from a flow needs the port and `describe` to address a composed child's leaves. That is a contract decision, not a schema file.
- Live preview for text, minimum, maximum and step fields, and literals for action arguments (the content node regenerates params from `Widget`, so literals need a `Widget` schema change).
