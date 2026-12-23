# 🫙️ Staging folders per writer (design, for after the tile switch)

`B` = `🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder`, `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Problem
Guest blobs go to one shared folder per user (`<data>/semio/guest-blobs`; browser: pinned under `guest:<plugin>`, never
acknowledged). A cancelled or failed import leaves its blobs there for ever.

## Rule
Only a blob that nothing has named, and only the copy of its own writer, is ever deleted.

- Not by age alone: an unsaved or not yet uploaded document may have its only copy in staging.
- Not by content: two documents can name the same blob.

## Design
1. A **writer** is one program instance of one process: `<process>-<instance>`. The host knows both; no wire change.
2. `blob-write` of a writer goes to `guest-blobs/pending/<writer>/`. `blob-load` reads the writer's folder, then the shared
   folder, then the mounted document folders.
3. **Promotion.** When a root is named (envelope `references`, or `BackboneMessage::StoredReferences`), its tree is moved
   (rename, else copy and delete) into the shared folder. `BlobFolder::secure` already walks the tree; promotion reuses it.
4. **End of a writer.** Instance close, cancel or failure of its last job: the writer folder is deleted.
5. **Crash.** A writer folder carries an exclusively locked `alive` file. At start, unlocked folders older than one day are
   deleted. The lock is released by the system when a process dies, on all three systems.
6. Deleting reports progress and can be cancelled; it runs off the turn that asked for it.

The shared folder is not swept: that needs the roots of every document of the user and is a separate question.

## Browser
The store already has holders and `collect(live, {collectable, graceMs})`; nothing calls it. Guest writes pin under
`guest:<plugin>:<instance>:<tab>`; promotion adds the document's holder and acknowledges the guest's; at worker start,
`collect` with `collectable` = guest holders whose tab holds no Web Lock of its name, grace one day.

## Files

| File | Change |
| --- | --- |
| `B/🦀️.rs` | `BlobFolder::writer`, `promote`, `retire_writer`, `sweep_dead_writers`; `guest_write` / `guest_read` take the writer |
| `B/🧬️schema/{🔣️.json,🟦️.ts}` | layout: `pending/<writer>/`, `alive` |
| `B/🧪️tests/{🧫️fixtures,🦀️.rs,🟦️.ts}` | shared script: write, name, cancel, crash, two writers of one blob; TypeScript checks addresses with `@noble/hashes` |
| `M/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/🦀️.rs` | pass the writer; retire it with the instance |
| `M/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📖️reads.rs` | the same for the program bridge |
| `M/🏪️store/🔄️sync/🖥️native/🎭️actor/{📁️actor-folder-persistence-and-watcher,🫧️actor-blobs}/🦀️.rs` | promote when a root is named; read writer folders |
| `M/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts`, `…/🧩️module-loader/🟦️.ts` | holder per instance and tab |
| `M/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts`, `…/📁️folder/🫧️images/🟦️.ts`, worker start | acknowledge on naming, call `collect` |

## Order
Folder layout and laws first, then the native hosts, then the browser. Each step leaves a working system: reads fall back to
the shared folder.
