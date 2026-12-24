# Can underlay content live in the new blobs? (read 2026-12-22, live tree, nothing run)

Answer: the design fits, the client half does not exist yet. Not usable today.

| Question | Finding | Where |
| --- | --- | --- |
| Content type | A blob is any bytes. The reference in a mutation is an image only: root of a pixel tile tree, width, height. The hub walks that tree and refuses anything else as malformed. | `📡️wire/🫧️blob`, `🎮️mutation/🖼️image-reference`, hub `🔌️document-socket/🫧️blob` `admit_references` |
| Limits | 64 KiB a blob, 1,024 addresses a query, 64 a fetch, 8,192 bytes of reference text an operation, 4 GiB a space | same, `🧱️chunk-cas/🫧️tile-blob` |
| Address | BLAKE3 of the raw bytes | same |
| Hub stores and serves | Yes, per space, with rights and quota. A batch that names a blob the hub lacks is refused with `sync.blob-missing`; the sender uploads and sends again. | hub `🫧️blob` |
| Browser and store | Nothing found: no blob or image-reference use in `🛰️backbone` (sync worker) or `🏪️store` (searches completed). Nobody uploads, fetches or keeps a blob on a client. | |
| Plugin guest | No way to put or read a blob. `🔌️plugin/🧬️schema/📦️blob-custody/README.md` says its contract is not mounted. | |
| Peer without the blob | The hub refuses the batch until it is uploaded, so peers behind the hub can always fetch. A client's own waiting state does not exist. | |
| Undo | Would work: undo removes the reference, blobs are never deleted. | |
| Collection | None: "nothing deletes one". | `ArtifactBlobCasStorage` |
| Saved documents | Not decided in code: nothing puts blobs into an archive, so a saved file would lose the drawing today. | |

Missing, in order: client upload and fetch in the sync worker; local storage of blobs; blobs in saved documents; a guest call to put and read them; a reference for plain content (address list and length instead of a pixel tree). That is several owned areas, not a small patch, so none was written.

What underlays do meanwhile: content stays in the model in chunks with their own checksum. Moving a chunk to a blob later changes where the bytes live, not the drawing format; the chunk size would drop from 98,304 to 65,536 bytes and the checksum from SHA-256 to BLAKE3.

Limits of one edit, read in code, to be measured: a batch to the hub 1 MiB (`DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`); the browser actor queue refuses an ordinary message body over 262,144 bytes (`📤️atomic-actor-send.rs`). Whether the second also applies to a browser document without a hub is NOT known; it decides whether a large import works there at all.
