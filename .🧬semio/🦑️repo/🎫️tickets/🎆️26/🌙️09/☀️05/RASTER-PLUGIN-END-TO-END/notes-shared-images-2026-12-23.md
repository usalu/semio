# Shared images outside the guest (package P3)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `M/🏪️store/🔄️sync`, `W` = `M/🏪️store/👷️worker`, `R` = `M/📺️renderer/🧑‍🎨engine`.

No file of a crate in the raster `Cargo.lock` was edited. There is no edit to apply to a frozen crate.

## How it works

- **Upload.** An edit whose envelope names images stays in the outbox. The client walks each tile tree, asks `BlobQuery` (up to 1024 addresses), sends `BlobPut` (8 unanswered at most, deflated when smaller), then sends the edit. Nothing that waits behind it overtakes it. A lost socket asks again, so what arrived is not sent twice. Sans-IO engines, one scenario: `S/🫧️blob-transfer` (Rust), `W/🫧️blob-transfer` (TypeScript).
- **`sync.blob-missing`.** The batch goes back to the front of the outbox, the hub is asked again, the batch is resent. After 3 misses in a row the upload stops until a person resumes it or the socket reconnects. Never withdrawn.
- **`local.blob-unsupported`** is gone: Rust enum, JSON schema, TS code list, both fixtures, wgpu vocabulary, React notice, EN and DE texts.
- **Fetch.** Images named by a remote `Commands` frame are fetched (native: into the folder binding, else the guests' staging folder; browser: the blob cache). A guest load that misses is remembered: native `blob_folder::take_wanted` drained by the hub actor; browser a `BroadcastChannel` (`W/🫧️blob-transfer/🙋️want`) after the dev route.
- **Progress and cancel.** `ArtifactSyncStatus.blobUpload {completed, total, sentBytes, paused, fault}`; actor message `blobUploadPaused`. The React sync card shows a progress bar and "Cancel upload" / "Resume upload" (EN, DE). Cancel pauses the transfer; the edit is kept.
- **Folder documents.** The browser worker puts every blob of the covered edits on the dev route before the archive PUT (`W/📁️folder/🫧️images`); a refusal is `folder-write-failed` and retries.
- **wgpu web.** `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🫙️guest-blobs` takes blob effects out of every turn in `submitTurn` and completes them through the extension completion door.
- **`LocalDocumentArchive.references`** is a list of canonical lines (Rust `Vec<String>`, TypeScript `string[]`), so it names any number of images. Writers: `image_reference_lines` / `imageReferenceLines` (at most 94 references a line). No producer fills it yet.
- **A line that cannot be read** is never read as no images. Native: the archive is not written and `blob.references-unreadable` is raised; an authored batch with such a line is refused and withdrawn; upload and fetch report it. Browser: the folder write fails (`folder-write-failed`), the hub send stops with a conflict. Hub: already refused (`sync.blob-invalid`). Fixture: `S/🫧️blob-transfer/🧪️tests/🧫️fixtures/🖼️references` (5,000 images, broken lists), one digest checked by Rust and `@noble/hashes`.
- **Root blobs** asked for on their own are recognised by their header, so one missed load fetches the whole tree.
- **Order.** An atomic (original media) group now waits for single edits made before it, and goes through the images gate (`relayAtomicHubPart` no longer sends around it).

## Copy, archive export, clipboard: description only

The history log (spr) does not keep an envelope's `references`, and an archive is pack plus spr. So no layer outside the guest can tell which blobs a document needs. Needed:

1. The guest lists the image roots of its snapshot and of the history it keeps for undo (raster code: a `references()` over the snapshot, like the mutation leaves need).
2. The host passes them as `references` with the archive. Folder documents then secure them (done for this field).
3. Copy within a space: nothing to move, blobs are keyed by space. Copy to another space or export to a file: walk the trees (`blob_links`) and carry the blobs; the archive format needs a blob section for a self-contained file.
4. Clipboard: the fragment carries the refs plus either the blobs (bounded) or the source space, and paste writes them through `blob-write`.

## The envelope's own line: edit for the frozen crates (not applied)

One operation's `references` is still one line of at most 8,192 bytes, about 94 images. Above that `envelopes_of` already fails with `LimitExceeded("causal image references")`, so nothing is lost silently, but the edit cannot be made. To lift it, keep the field a `String` holding canonical lines joined by `\n`:

1. `replication/🎮️mutation/🖼️image-reference/🦀️.rs` (crate `semio-framework-replication-mutation`): add `pub fn lines(references) -> Vec<String>` (chunks of 94 of the sorted, deduplicated list); `line()` returns `lines().join("\n")`; `parse()` splits at `\n`, refuses a line above `ENVELOPE_REFERENCES_MAXIMUM_BYTES` and compares the whole text with `line()` of what it read.
2. Remove the total bound of 8,192 and use the payload bound (`DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD`-sized fields) in: `replication/🔗️causal/🦀️.rs:853`; `🚪️io/💾️binary/🔗️causal/🦀️.rs:356` (`read_document_backbone_text`); `…/🛬️retained/🦀️.rs:89`; `…/🛬️retained/recipient.rs:20` (`limit` for `F::References`).
3. In the same change, TypeScript: `🖼️image-reference/🟦️.ts` (`imageReferenceLine` and `parseImageReferenceLine` as in 1; `imageReferenceLines` already chunks) and `🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts:213`.

The TypeScript side was left as it is, so that both languages keep refusing the same envelopes.

## P2: what the retry trigger must do

Needed because a checkpoint names no images: the guest is the only one who knows the roots, and the host learns them from the loads that miss.

1. **A missed load does not end the job.** `ImageTileJob` (`🫙️image-tiles/⚙️job`) returns `raster.tiles.missing` at the first `Err` reply. Instead: note the image as pending, go on with every other image and blob, and end with the number missed. All roots are then asked for in one pass.
2. **Roots come from the snapshot**, not from re-encoding resident pixels: after a bootstrap there are none. For each image load the root, then its nodes, then its tiles (`blob_links`).
3. **Retry while something is missing.** The job's completion dispatches `loadImageTiles` again with `Effect::DispatchAction { delay_ms }`: 250 ms, doubled each time up to 5,000 ms, back to 250 ms when a pass loaded anything or the document revision changed. It does not give up while the instance lives: the hub may be reconnecting or the author still uploading. `pending_effects` alone is not enough, it runs only on a render, and nothing renders when blobs arrive.
4. **Only one pass at a time** per instance; `BlobDemand` keeps suppressing the revision-driven dispatch while a pass or its timer is outstanding.
5. **Stop** on instance close and on the user's Cancel; a "Load again" action calls `retry_load`. Show "Waiting for parts of the image." while pending.

What the host does with it: native, the first pass records every missed root, the hub actor fetches each whole tree (root recognised by its header), and the next pass finds everything. Browser, a load already waits up to 8 s for the blob, so the first pass often succeeds. Not verified: that the wgpu shell honours `delay_ms` (the React shell schedules it).

## Not done, and limits

- The Rust wasm document actor (`S/🌐️wasm`) uploads nothing: it has no blob store. It now keeps a batch answered `sync.blob-missing` instead of withdrawing it, but cannot complete it.
- The native wgpu shell shows no upload progress and has no cancel control; the actor supports both.
- A canonical checkpoint pair carries no references: after a bootstrap, images arrive through guest misses, once the guest retries (section below).
- Browser guest pins (`guest:<plugin>`) are never acknowledged.
- A browser guest miss with no holder answers after 8 s.
- Extension actors' and jobs' blob effects are not served natively.
- The hub keeps blobs for ever (unchanged).

## Verification

- Rust (`cargo check --all-targets` of `semio-os-store-sync`, `semio-os-store-sync-native`, `semio-framework-blob-folder`): passes.
- Rust tests: `semio-os-store-sync` 29 of 29, `semio-os-store-sync-native` 26 of 26 (with `SEMIO_TEST_ARTIFACT_DIR` set; without it 3 folder durability tests fail for want of it), `semio-framework-blob-folder` 8 of 8.
- Bun: both transfer engines and the wire frames (`@noble/hashes` over every stored blob), the worker's own outbox, hub frame and ack code with an edit that names an image over a modelled socket (blobs first, resend after `sync.blob-missing`, never withdrawn), guest blobs React and wgpu, blob store, blob folder, worker durability and import-graph tests pass.
- That worker test found a defect that was in both engines before it was fixed: a finished upload that was told its own images again started over, so the edit was never sent. The engines now keep a finished upload unless a new image is named.
- OS vitest: 809 of 811; the two failures (`x-semio-create` vocabulary, a backbone message error text) are in files this work did not touch. ShellSync component and shell command-rejection tests passed through `repo test-file`.
- `W/📮️hub-outbox` tests: 16 of 16. The harness and test imported `🗄️durable/🔗️binding`, which the outbox does not use; they now import the outbox. The two record-id failures were stale expectations of an earlier design (one stored record `atomic:<edit>`): the later law `W/🧪️tests/🔒️atomic-edit-durability` demands one record per row, written in one transaction, and the outbox does that. Behind them was a real defect: after a reload the atomic group overtook an edit made before it. Fixed in the outbox. `🗄️durable/🔗️binding` is now imported by nothing; it was not deleted.
- Seven files of the refusal removal (`local.blob-unsupported`: the sync enum, schema, law, two fixtures, `route-and-chrome`, `window-actions`) went back to the content g1-server and g1-m15 still hold (without the removal), at 03:09:46 and at 05:23:22. Removed a third time at 05:58. This machine is behind the fleet and these files had incoming versions pending, so the removal was probably not published. **Check before the next commit**: `grep -rn blob-unsupported 🧰️framework` must be empty.

- `semio-renderer-wgpu-shell-vocab` passes `cargo check`. `semio-renderer-wgpu-shell-window-actions` could not be checked: its dependency `semio-renderer-wgpu-program-bridge` does not compile (`native_transaction`, `matches_key`, `transaction_turn`; in the program exchange and bridge, edited by others). The edit there is one removed match arm. The mcp test that got `blob_upload: None` was not compiled.

Not run: any hub, any real browser, any wasm guest. The native actor's transfer integration compiles and has no test of its own; "two clients converge" is proven for the engines against a modelled hub.
- Fleet: after the last edits all 54 changed framework files were compared with g1-server and g1-m15; 47 were identical and the other 7 were the ones above, where theirs held nothing but the removed lines. `repo replica conflicts`: two of this session's writes lost to g1-m14 (the MCP test, `replication/🟦️.ts`); both files still hold this work's lines. Two writes of g1-server and g1-m21 lost to this machine; their text was the same file without this work's last line.
- `semio-os-store-sync-tests-1` did not compile: a law used `withdrawal_closure` without importing it (same on g1-server and g1-m15). The import was added.

### Last Rust run (`p3-test-8`, with the follow-ups; all four crates compiled)

- `semio-os-store-sync` 30 of 30, `semio-os-store-sync-native` 28 of 28, including the 5,000-image and unreadable-line tests.
- `semio-os-store-sync-tests-1` 53 of 54: the archive authority law expects a 262,145-byte backbone message to be refused and it decodes (the hot byte limit; the OS vitest failure "hot byte limit" is the same subject). Not this work.
- `semio-os-store-sync-tests-2` 39 of 45: six replay, hydration and retirement laws of the store engine (`original caller has no parent source supplier`, a close without progress, a history preview without progress, two expectations about refusals). Not this work; not compared with a run without it.
