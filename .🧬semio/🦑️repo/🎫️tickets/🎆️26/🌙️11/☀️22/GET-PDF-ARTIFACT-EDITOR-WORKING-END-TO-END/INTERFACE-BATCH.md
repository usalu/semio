# Interface batch: one version step for everything (2026-12-23)

A new channel version (`CHANNEL_VERSION`, 26 today) makes every host refuse every plugin built before it (`admit_guest_channel_version`), so every plugin has to be built and described again. There is exactly one step, after the first launch, once A, B and A2 are in and all entries below are finished.

"Interface" means: the WIT files, the frame and effect encodings both sides read, and the version constants. Read from source, nothing built.

| Change | Needs the step? | Reason |
| --- | --- | --- |
| Versioned edits (`FORWARDED-EDITS/interface-batch.patch`: first slice only, record rule and notices, nothing calls it; missing work in `FORWARDED-EDITS/INTERFACE-BATCH-PATCH.md`; continue once package A has compiled) | **yes** | Both ways without a step were checked and rejected. Inside the guest: no host returns anything that identifies the original effect. In the host: it learns of a replacement only afterwards, and one forgotten hook would let the wrong edit through silently (`FORWARDED-EDITS/HOST-BINDING.md`). The step adds one optional `forwardedRequest` to the invocation envelope and to `PureCommandRequest`. |
| Package A, flag `view_only` in the manifest | no | Missing means false in Rust (`serde(default)`) and in the reader of package B; no validator that rejects a descriptor without it was found. A plugin gets the flag when it is described again. For the first launch only stdio-pdf needs that, and A rebuilds it anyway. |
| Package A, rest | no | Guest code. Plugins that are not rebuilt keep working, but without the protection. |
| Package A2 | no | TypeScript between worker and shell. |
| Package B, turn race (`receipt-race.patch`) | no | Guest code; the statuses exist already. |
| Package B, queue | no | TypeScript. |
| Package C | none known | View commands read a preview inside the guest, the window is published by the shell. "Discard the result if the import finished meanwhile" may use the versioned edits. To be confirmed when C is designed in detail. |
| Removed surface receipts, `🎭️actor/🚪️lifetime/🎯️surface-view/`, `🎠️kernel/🧪️tests/🎯️surface-view-receipt.rs` | no | No WIT file and no generated type mentions them. The Rust test there sets `surface_view_receipt` on a turn result, a field that was not found in its definition, so the files appear not to be part of any build. They can go at any time. The browser bundle's worker source still reads `surfaceViewReceipt` (`🚦️request-beats-and-drive-pacing/🟦️.ts:27`); remove it there too. |

So the batch has **one entry** today.

## Until it lands
A handed-on edit has no document version. Package A refuses every edit during an import, finally and without repetition, and package B refuses instead of parking. What remains is what exists today: an edit handed on just **before** an import or load into an already open document, or the result of a file dialog that stayed open across it, can reach the new content. A file opened into its own new window is not affected.

## Rule for new entries
Add a row before writing code that changes a WIT file, an effect, a frame or a version constant. Do not raise the version in a package's own patch.

## Checks before it lands
All plugins built and described, the native, browser and MCP hosts rebuilt with the same constant, `CHANNEL_VERSION`, `APP_CHANNEL_VERSION` and `BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION` equal.

## Entry: image content held by the host, referenced by digest (2026-12-23, image size limit)

Proposed, not written. Details and numbers: `IMAGE-SIZE-LIMIT/README.md`.

| Change | Needs the step? | Reason |
| --- | --- | --- |
| Paged, content-addressed image content. The guest keeps a picked file in host storage instead of copying it into a mutation; the mutation carries digest, length, format and pixel size only. Needs: (1) a command that turns a finished `originalMedia` loan into stored content and answers its receipt, (2) a ranged read of stored content for the guest (preview and Save), in pages, (3) the store persisting that content with the document and sending it to other users once, before or with the edit that names it, (4) release when the last reference leaves history. `blob-custody.wit` has the message shapes (`begin-write`, `write`, `commit`, `read`), bound to `document`, `revision`, `link`; `effects` has `blob-write` with a contiguous `list<u8>`. Whether `blob-custody` can be reused is open: no use of it by the browser host was found (read, not built). | **yes** (WIT, effect and frame encodings; store wire) | Without it the whole file travels in history and on the sync wire: a causal envelope holds at most 262,144 bytes of diff and inverse, a canonical edit at most 16 MiB, the picker transfer at most 8 MiB. |

### Addition to the entry above (2026-12-23)

Design: `IMAGE-SIZE-LIMIT/CONTENT-BY-DIGEST.md`, schema beside it. The step also needs a content list on the causal envelope (replication wire, hub admission and log, checkpoints), because hosts cannot read plugin operations. Migration: none.

## Entry: whole authored edits through the hub (2026-12-23, atomic admission)

Written, not compiled: `ATOMIC-ADMISSION/` (four patches). Design and order: `ATOMIC-ADMISSION/README.md`.

| Change | Needs the step? | Reason |
| --- | --- | --- |
| No new WIT, effect, frame or version constant. The guest starts to use what both sides already define: port messages carrying `0x80 0 'G' 1` parts, socket tags 8 (client) and 16 (hub). | **no new encoding, but not mixable** | **Hub, browser worker, native and wasm sync hosts, MCP gateway and plugins must be updated together.** A new plugin on an old Rust host is refused (the host reads a part as a malformed batch). An old Rust client cannot read tag 16, so it fails on any document that holds such an edit. A new plugin with an old hub reconnects without end (the old hub closes the socket on tag 8). Nothing checks this, so landing it together with the version step above is the safe way. |

## Entry: whole-edit scope and refusal codes (2026-12-23, atomic admission follow-up)

- Hub wire: a whole edit outside the socket's document, actor or schema is answered with `Ack` `Rejected` carrying one message code `atomic.scope.{foreign-artifact,foreign-actor,foreign-schema,mixed-transaction,duplicate-operation}`; lost authority now closes `4401 unauthorized`. Schema `🌎️hub/🏗️bootstrap/🔌️document-socket/🧬️schema/🧩️atomic-admission/🔣️.json`.
- Worker/shell contract: new closed rejection code `local.hub-outdated` (TypeScript, Rust `CommandRejectionCode::LocalHubOutdated`, schema, English and German).
- No host-plugin interface change. The plugin port gains a separate byte bound for carrier parts.
- **Hub, hosts and plugins must be updated together.** A new client against an old hub ends the edit once with `local.hub-outdated`.
