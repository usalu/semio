- **What it mends:** on live TypeScript cannot read 22 of glTF's 143 kinds of mutation from their text form, among them changes to materials, cameras, images, samplers and skins. A document with such an edit is refused there.
- **Two stages, in this order:**
  1. `gltf-provenance-is-required` (5 files): the reader for `changeOmittedOpaqueGlbChunks`, and the snapshot reader demands `omittedOpaqueGlbChunks` as schema, GraphQL and test do. A doubled key leaves the schema file.
  2. `gltf-reader-knows-every-mutation` (28 files): the 21 other readers, their lines in the table, one small helper, and the sample case for the omitted chunks, which was missing since this morning's landing.
- **Strictness:** the new readers follow the JSON schema, its number limits too, and refuse unknown fields.
- **Tested outside the sealed line:** the whole corpus 658 of 658; SQLite snapshot and opaque provenance 15 of 15; 2,790 altered payloads over the 22 kinds, on which the readers and Ajv agree every time.
- **Names:** no new folder shares its first emoji with a sibling (compared by hand, not with the repository's rule function).
- **Found, not changed:** Rust and the older TypeScript parsers on the schema side do not check the schema's number limits; Rust seems to accept unknown fields (read, not run).
- **Not run:** Rust; its behaviour in the new case is read only. No Rust test reads that case yet.
