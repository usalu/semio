# 🗄️ Imported files in flow evaluation (stack E, `flow-extensions-next/11` to `19`)

State, 23 December 22:2x: patches written and dry-run clean in order on B, C, D (and on the whole E list). **Nothing Rust compiled or run. The TypeScript test is queued and has no result.** App wiring is not written (see below).

## Patches, in this order

| # | What | Owner of the lines |
|---|---|---|
|11|`BlobReference` derives `NativeReceive` and `DslReceiving`|g1-m21's module, additive (live tree did not have it)|
|12|`inputContent` in the flow JSON schemas and the dsl-native corpus|flow|
|13|the widget in Rust: every exhaustive match, canonical, SQLite, retained copy, seeds, ports|flow. **Apply with 14**, alone it does not compile|
|14|the arms in the flow, procedural and playbook plugins, generation SQLite tables, generation3d text mirror|gen2d, gen3d|
|15|`references()` of add and change widget, clusters included|flow|
|16|new crate `semio-framework-content-feed` (`🧰️framework/🔨️modules/🚚️content-feed`): gate, store, states, splice; schema, Rust and TypeScript, scenario fixtures|flow|
|17|extension runtime: `content.write`, `content.release`, `with_content_store`|framework; needs c4a|
|18|browser `ShellHost` and native `ProgramBridge` turn a write request into a lane frame|framework shell; needs c4a|
|19|blob-port `BlobWaiter::Resume` and `take_resumes`; reactor drives the mailboxes|see below|

**Workspace member to add:** `🧰️framework/🔨️modules/🚚️content-feed/📦️packages/🦀️rust` (`semio-framework-content-feed`, `@semio-tech/content-feed-rs`). `semio-framework-blob-port` is already a member.

### Which lines of 19 are g1-m21's
Taken from their uninstalled `🐍️blob-port-wire.py`, adapted to the live `BlobMailbox::of_instance` / `instances`: the module `⚛️reactor/⏲️tasks/🫙️blobs` (drive loop, close), its `Cargo.toml` line, the `mod` line, the close call in `cancel_instance_tasks_step`. Ours: the resume waiter, its blob-port test, the `DispatchAction` for each resume and the `drive_blob_ports()` loop before the registry drain.
**Do not run their script unchanged on top of 19:** it writes the same module (thread-local mailboxes) and adds a second `drive_blob_ports()` call whose resumes would be dropped. Their surface redraw, render scope and tool-run mailbox are not in 19.

## Contract gen3d builds on

| Thing | Shape |
|---|---|
|Widget|`{"kind":"inputContent","id":…,"file":{"root":"<64 hex>","byteSize":n,"mediaType":"model/step"},"name":"part.step"}`; Rust `Widget::InputContent { id, file, name }`, `semio_framework_artifact_flow_flow::BlobReference`|
|Operator kind, output|`primitive.content`, output channel `content`, value type `content`|
|Value an operator gets|`{"$schema":"content","root":…,"byteSize":…,"mediaType":…}`; `byteSize` is a decimal. No `name`, so a rename recomputes nothing|
|Importer operator|input of value type `content`, and input `decoderVersion` with a declared default = its decoder version. Declared defaults are merged into the input before `node_hash`, so the version is in the cache key. This is a convention; nothing enforces it|
|Bytes in the extension|whole before the `evaluate` that needs them: `semio_plugin_extension::extension_runtime_lift::with_content_store(|store| store.read(root, offset))`, at most one 64 KiB page per call, `None` past the end or while incomplete|
|Import edit|one edit: add the content widget, the importer node, the wire. Undo removes all; the gate releases on the next `retain`|

## Feed

`content.write` request (guest): `{"windowId","windowKindId","holder","extensionId","root","byteSize","offset"}` plus `"$leaf","from","length"` when bytes go. The shell loads blob `$leaf` and sends the c4a frame: header = the rest, body = the range (at most 61 440). No `$leaf`: an empty body, asks what is held. Answer `{"$content":{"root","byteSize","held","next","complete"}}`. The store checks the whole file against `root` (at most 1 MiB hashed per call) before `complete`. `content.release` takes `{"holder"}`; a holder ending in `/` releases by prefix.

One call per file is under way. A new holder of a held file is named to the extension before an old one is released.

**Deviation from "reading goes through blob-port":** the guest reads only the tree's index nodes through blob-port; leaf bytes are read by the shell's blob store. The c4a lane is shell-side only (the guest requester path is UTF-8 JSON), so otherwise every byte would pass guest memory and need a new `Effect` and WIT shape.

## States

`loading` (percent), `missing` ("Waiting for … to sync"), `damaged`, `unsupported`, `cancelled`, en and de (`ContentStatus::labels`). `pending_downstream(wires, blocked)` names every node that waits and its cause. A held-back evaluation stays a pending evaluation, so the node and what follows show as busy, not failed or empty.

## Not written: app wiring (flow editor, generation3d)

One `ContentGate` per app instance and window session. Where the pending extension evaluations become invocations:

```rust
let mailbox = BlobMailbox::of_instance(context.app_instance_id);
let waiter = BlobWaiter::Resume { action: "flowEvalTick".into(), args_json };
pending.retain(|row| gate.admit(&row.extension_id, &format!("{window_id}/{}/{}", row.neuron_id, row.node_hash), &row.input_json));
gate.retain(&live_holders);
let step = gate.step(&mailbox, Some(&waiter));
// step.calls    -> ExtensionInvocation::new(call.extension_id, CONTENT_WRITE_CAPABILITY, call.request_json(window_id, kind), "flowEvalResolve")
// step.releases -> ExtensionInvocation::notify(extension_id, CONTENT_RELEASE_CAPABILITY, {"holder":…})
```

In the resolve command, before the evaluation branches (like the drawing-scene answer): `gate.answer(extension_id, output)`, or `gate.fail(extension_id, root, fault_code)` on a fault, then arm a tick. Also still to do there:

- `admit` must see every pending evaluation, and `live_holders` must be all of them plus evaluated content consumers, or a finished node's bytes are released and fed again.
- `gate.close()` on window and document close; a cancel control calling `gate.cancel(root)`, a retry calling `gate.retry()` and `mailbox.retry_missing()`.
- Painting the state words on the node.

## Other limits

- Browser-wgpu shell (`🐚️plugin-bridge` TypeScript) and headless MCP do not splice `content.write`.
- generation2d/3d binary snapshot codecs, and the plugins' TypeScript, proto, GraphQL and JSON schemas and SQLite TypeScript twins, do not know `inputContent`. A generation document holding one cannot be saved in those forms (gen2d, gen3d).
- The store's budget is 512 MiB, the guest memory maximum: a file near that size cannot also be decoded. Importers declare and refuse.
- A lost extension worker loses its store, and no gate call resets a file that was already held: not solved.
- Fetch of `b` blobs from the hub is g1-m21's client; without it a second device stays `missing`.

## Tests

`python3 one-local-run.py test-file 🗑️generated/fc/content/🧪️tests/🟦️.test.ts` (a copy of patch 16's TypeScript with adjusted imports), queued 21:51, no result yet. Delete `🗑️generated/fc` afterwards. Scenarios: round trip, random offset, resume, cancel, release, damaged leaf, missing leaf, undo, states, splice; the Rust runner reads the same fixtures.
