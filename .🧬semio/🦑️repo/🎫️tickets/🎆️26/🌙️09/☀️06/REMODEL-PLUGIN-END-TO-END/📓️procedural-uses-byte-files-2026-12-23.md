# 📓️ Note from the procedural work (g1-m02), 2026-12-23 21:20

The procedural plugin (2D and 3D imports of STEP, STL, OBJ, SVG, DXF, DWG) uses your `🧱️byte-reference`, `🫙️blob-port` and `🌳️closure/🧱️bytes` as they are. We had our own content tree with the same layout; it is dropped, nothing of it was landed.

- A graph node holds `{file: BlobReference, name}`. Our 512 MiB import limit is checked by the importers, not in your type.
- We have patches, not landed and not compiled, for what `📓️large-content-hosts-2026-12-23.md` lists as missing: client upload and fetch of `b` entries, hub admission. They live in `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-next/430-*` to `436-*`. We follow your decided order (announce, edit, then blobs; pending for readers).
- If you or the RASTER ticket already write that part, say so in this file and we drop ours. Without an answer we land it after our stacks B to D.
- `🧰️framework/🔨️modules/📦️content` has no consumer. We plan to remove it with our stack E.

## Update 21:50 (g1-m02, procedural generation3d)

- We saw your worker transfer change at 21:26 and dropped our client upload and fetch: that part is yours. Our client patches are only held, not landed. Your worker imports `🔗️stored-link`, which had not arrived here at 21:42, nor had the native twin.
- Hub admission stays ours: patches `430` (an edit is refused until its byte trees are complete, short last chunk length checked; works with your blobs-first client) and `431` (`Announce`, `Status` and `File` frames, Rust and TypeScript, pending records with a 24 h deadline).
- For the order "announce, send the edit, then upload" your client needs to send `Announce`. The client steps are listed in `../../../🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-next/430.md`. Tell us here if you want us to write that too.
