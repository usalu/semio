# 🔁️ `Effect::LoadDocument` on a document open in a hub space

Traced by reading code on 2026-12-22. Nothing was run. Paths are under `🧰️framework/`; `OS` = `🛍️products/💻️os/🔨️modules`, `SH` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`, `PORT` = `SH/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts`.

## Verdict
A whole-document replacement of a hub-bound document is now **refused** in the React and wgpu shells, and the MCP gateway already refused it. React opens the result as a new document on this device; wgpu hands it over as a file. "What happens" describes the path without the guard.

## What happens without the guard
1. The shell retires the document's port and loads the pack and empty log into the program (`PORT:259-262`). The load sends nothing to the backbone worker or the hub. The worker keeps its hub cursor and outbox and is not told of a replacement.
2. The shell binds a new port (`PORT:196`). The guest uses `attach_hot_backbone` (`OS/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs:350`), which only pumps. It does not call `announce_history` (only `attach_backbone` does, `OS/🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:268-292`). So neither genesis nor log of the replacement leaves the replica.
3. **Local replica:** diverged. Same document id, different base, empty event log.
4. **Other participants:** see no change.
5. **Their next edit:** the hub relays it (`OS/🏪️store/👷️worker/📡️hub-frames/🟦️.ts:131`) and our new store applies it. PDF mutations declare no dependencies (default `📡️replication/🎮️mutation/🦀️.rs:48-50`; no override in the PDF artifact), so the causal DAG does not hold it back (`📡️replication/🔗️causal/🦀️.rs:575`). It lands on the redacted base although it was authored against the original: index- or path-addressed changes can hit other content. If it cannot apply, the port receive fails and the shell closes the document (`PORT:183`, `failDocumentBackbone`).
6. **Our next edit:** goes through the worker to the hub (`PORT:201`, `OS/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts:154-185`; same document id, so it passes the scope check). The hub refuses only unseen dependencies (`OS/🛢️db/🗿️artifact/⚙️engine/🚦️engine-submit-pipeline/🦀️.rs:16`); ours has none. It applies to the unredacted state and records a path conflict when the path has another last writer (`🧾️wal-batch-state-retirement-and-document-state/🦀️.rs:308`). An edit that replaces a whole page's content would then publish part of our redacted view as an ordinary edit, with the original still in history.
7. **Reopening from the hub:** the hub's checkpoint plus tail is installed (`📡️hub-frames/🟦️.ts:109`). The original content comes back, with our later edits applied on top.

Not traced: whether a reconnect without reopening re-bootstraps the new store; hub checkpoint creation timing.

## Can the editor know the document is shared?
No. `ArtifactCommandInputs` carries command, snapshot, config, history, interaction, hover, context and operation; `AppOperationContext` carries ids, revisions and the authoring seed. None states persistence. The store's backbone descriptor is not exposed to apps and reads `actor://<runtimeKey>` for folder and hub alike (`🛰️backbone/🔗️binding/🟦️.ts:196`); the key does encode `local` or `hub` (`OS/🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts:16`), but parsing an opaque key inside a plugin would be a hack.

**Missing signal:** the open document's persistence class (`persistedLocalOnly` / `persistedShared`, or none) in the operation context and view, set by the host at bind time.

## Which flows emit `LoadDocument`
Every one of these on a hub-bound document diverged silently in the way above, so the refusal keys on the binding, never on a tool name.

| Flow | Path | On a hub-bound document |
| --- | --- | --- |
| Example pick / new-from-example | `OS/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs:514-518` | refused, picker restored |
| Importer and natural-file loads into the current program, including `requestFileOpen` → import action | `OS/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs:231-244` | refused |
| Editor whole-document commands (`load_example_effect`, e.g. PDF redaction and removal) | stdio contract | refused |
| Shell Open file, Import document archive, spawned or switched programs | fresh instance holding no document (`SH/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`), not the effect | unchanged |
| Hydration and reopening from the hub | backbone bootstrap, not the effect | unchanged |
| Boot example of an uninitialized session | `SH/📋️panel-hosting/🔶️brand/🟦️.tsx` | not started when the session already holds a hub document |

Folder-only documents, playgrounds and programs holding no open document load as before. Every space document is hub-bound (`resolveDocumentOpeningBindings`), single-user spaces included, so these refusals apply there too.

## The guard
**React** (`SH/⚡️host-effects/📥️document-load-effects/🫱️shared-replacement/🟦️.ts`): the check (`hub` persistence binding on the program instance) runs before the port is retired or anything is loaded. `settleRefusedReplacementV1` opens the content as a new local document (the route Import uses); if that fails it downloads the natural file, else the `.semio-archive`.

**wgpu** (`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🫱️shared-replacement/🦀️.rs`, guard in `⚙️settings-and-dock-persistence`): same rule over `ShellSyncChannel.hub_owner`. It only downloads: on native the natural file written by a fresh instance, else the `.semio-archive`; in the browser build always the archive, because the bridge has no export door.

Both read `🫱️shared-replacement/🧪️tests/🔣️.json` for the routing rows and the EN/DE notices.

**Late attach:** an effect requested before the hub document attached (the boot example) is dropped with "load cancelled", without a copy.

**MCP gateway:** `🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs` already refuses with `document.hub-replacement` (EN/DE remedy in `🔀️dispatch/🔌️channel-port/🦀️.rs`, test in `🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs`).

**`importAppMedia`:** both shells call it on a fresh instance holding no document.

## What the user sees in a hub-bound space
Picking an example or importing into the **current** document: the shared document is unchanged, the example picker goes back, and the content opens as a new document **on this device** with a warning that says it is not part of the space (wgpu: it is downloaded). There is no path that creates it as a new document **in the space**: `space-artifact-create` takes a kind and a name, no content.

Not verified: no app was run against a hub, no Rust was compiled, and the React owner's `sharedAtRequest` capture has no unit test.

## Proposed event-sourced design (not implemented)
**Recommended: a new document for the cleaned content.**
1. The editor emits a `PublishRedactedCopy` intent: pack, plus source document id and source head.
2. The host creates a new document in the same space with a new id and that pack as genesis. Its log holds no ancestor of the removed content.
3. A `document-superseded-by {newId, reason, actor, time}` event is appended to the old document. Clients show a banner and offer to open the new one; the old one stops accepting edits once the owner confirms.
4. The old history stays. Deleting or restricting it is a separate, explicit owner action with its own confirmation, never automatic. The source id in step 1 is visible only to those who may read the old document.
5. Edits made on the old document after the source head are listed for manual re-application; they are never replayed automatically, since they could reintroduce removed content.

**Alternative: a replacement event in the same document** (`DocumentReplaced {packHash, baseHead}`, ordered by the hub; later edits must depend on it, earlier-based ones are refused). Links and membership survive, but every replica, checkpoint and export must honour the barrier, and the old content stays readable by everyone who can read the document. It cannot serve redaction, whose point is that readers lose access.

The refusal is what exists today; either design would let a removal reach a shared document.
