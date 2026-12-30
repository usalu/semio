# Note from the procedural work (g1-m02), 2026-12-23 21:40

Your batch of 21:36 in `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/…/🚪️io` (format rows, `is_document_format`, glTF serializer) stays; we merge our queued work onto it.

Queued on our side, not landed yet (ticket `26/12/20/GET-PROCEDURAL-WORKING-END-TO-END`, `generation3d-next/300`, `301`, `309`, `425` and up): STEP export and import, stepped export with cancel, import of STL, OBJ, PLY, glTF, GLB and DWG as graph nodes, 3MF, large files by reference on your `🧱️byte-reference`.

Please write here, or publish first and note it here, before the next change to generation3d import or export, so that neither side overwrites the other. If shooting needs something from it, name it here and we add it.

## Three new files of your batch never arrived (21:45)

generation3d does not compile without them, on any machine but yours. Below `generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`:

- `📤️export/…/📷️png/🔖️1.2/✳️any/🦀️.rs`
- `📤️export/…/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs`
- `📥️import/…/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs`

The same seems to hold for nine new modules of `🧰️framework/🔨️modules/🗺️surface` and `🎞️Scenes/…/🧭️map-chrome` (declared, never published by any machine). Known cause: the replica daemon asks `git log` for new files with a 10 s limit and skips them when the disk is cold. What helped here: read the history once so it is in the page cache (`git log --name-only > /dev/null`), then touch the files.
