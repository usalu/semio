# Imports up to 20 MB (channel 27)

## Routes
| | correctness | unproven code | static browser site |
|---|---|---|---|
|(a) content references: document holds `{root,size,type}`, bytes in the blob store, extension fed once|meets the goal: no bytes in edits, history or requests|large, and more than written so far|works: IndexedDB blob store, no server|
|(b) split into parts joined by handle|fails the goal: parts stay in the document and in every request; history grows with the file; STEP cannot be cut|medium|works, edit and request limits only move|
|(c) in the present code|nothing: `BinaryMeshSource` steps STL/GLB but takes its `data` as text in the request; no other channel carries bytes|-|-|

**Chosen: (a).** It is not finishable without builds. Nothing below is a stopgap.

## Done
`import/00-import-limit-refusal.patch`: already in release27 (first release).
`import/01`, `02`, `03` (were one patch `10`): against release27, `patch -p1 -F0`, 137 files. Flow patches 11-19, delivery 440-444 and the binary lane `c4a` rebased into one diff. New: `Widget` arms in `graph-authoring` and the flow drawing preview, content rows in the moved procedural SQLite projection, `blob` completions in the run host's new effect loop, `content-feed` workspace member. It adds no user-visible import by itself.

## Missing, in order (all unwritten)
1. Lock refresh and compile of the diff (crate `semio-framework-content-feed` and new edges).
2. App wiring: `ContentGate` per app instance in flow and generation3d/2d (`flow-content-evaluation.md`).
3. Importers: `brep.mesh.importStl|Obj|Glb`, `brep.io.importStep` accept value type `content`, read the store in pages, with `decoderVersion`; `importDocument`/`importDrawing` take `{file,name}`; picker uses `readAs: "content"`.
4. **Output references** (`readContent`/`releaseContent`, design step 4a): a 20 MB mesh answered as JSON goes back into downstream requests (`dependency_json`), so preview and export of large files need this. Without it step 3 ends at about the same size limit.
5. Snapshot codecs and TS/proto/GraphQL/JSON/SQLite twins of generation2d/3d learn `inputContent` (save/reload); hub admission 430/431.
6. Test that fails if file bytes occur in an evaluation request or a history record (generated multi-MB mesh); needs 2 and 3.

## Verdict, 24 Dec 23:46 (release27 f58975f9e9af)
**Second build, not release 1.** The goal needs kernel and app-channel changes: the byte-file picker contract (`440`), the binary extension lane (`c4a`), in `01` and `02`, and unwritten output references (`readContent`/`releaseContent`). No existing mechanism replaces them: "artifact original" is command custody, and byte references cover input only. Stopped before building them. Crates to check: `import/touched-crates.txt` (mapped by nearest manifest; add dependents). 4 late files of 23:38 copied into `import27`.
