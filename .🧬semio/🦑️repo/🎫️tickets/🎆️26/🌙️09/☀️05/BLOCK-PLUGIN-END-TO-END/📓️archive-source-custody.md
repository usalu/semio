# Exact source custody for restored Block meshes

The browser archive save path now copies custody only from the temporary holder that verified and pinned the portable archive’s attachments. Every bounded IndexedDB transaction verifies membership in that exact source holder before it writes the destination. A hash present only in the evictable cache or under another document’s holder cannot be included in the handoff. The source remains pinned during the copy. A cancelled copy may leave verified content under both holders and can resume without losing the source. The temporary holder is released only after all batches are held by the saved document.

The integration uses the actual portable restore path. It records the unique temporary holder together with the verified result and passes that pair into the saved-document handoff. Existing general blob-cache holds keep their ability to promote content from the cache where explicitly requested by other callers.

## Verification

- A restore handoff accepted an unrelated cached hash before the change, immediately releasing the source. The regression test reproduced the failure in `20261228T144644107Z-24811-f805jv`.
- Twenty-five focused archive and blob-cache tests passed in `20261228T144802739Z-40575-ulejtl`. They cover a cached foreign hash, a foreign hash pinned by another document, archive corruption, cancel and retry, and exact byte recovery from a new store with a zero cache budget. Independent BLAKE3 fixtures verify the content addresses.
- All 306 files in the local Pages publication match their recorded byte lengths and digests, totaling 100,082,328 bytes. Release receipt `bf9d8f8a937ff433015f7c27f033c3f49408ee0cff904810f94748e764601f56`, run `20261228T144845847Z-48968-b02c9d`. The current source change has not passed the full Pages build.
- The current Block guest, renderer, Puzzle guest and both verification watchers were observed live in `20261228T144812033Z-42229-3qwarj`. The Block guest remains in resource admission. No local release promotion or Git operation was performed.

Ordinary picker imports still need a reserved publication path that couples the live mounted operation with the exact staged model. The checked archive source holder supplies a reusable storage invariant once such a publication path identifies its own completed operation and durable owner. The [mesh import mount note](./📓️block-mesh-import-mount.md) tracks that gate.

The source-holder check is now used by the [standard browser library write](./📓️browser-library-mesh-custody.md). The separate post-save document holder described above has been replaced.
