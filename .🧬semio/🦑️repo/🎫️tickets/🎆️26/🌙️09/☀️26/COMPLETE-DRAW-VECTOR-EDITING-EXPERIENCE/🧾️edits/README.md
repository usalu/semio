# 🧾️ Edit lists for the joint check

One JSON file per plan. Nothing in here changes the tree.

```json
{ "plan": "plan-export-route.md", "owner": "Draw: colour, export, view", "after": ["eps-export"], "complete": true,
  "edits": [ { "id": "1.1", "file": "path from the repository root", "find": "exact text", "replace": "exact text", "note": "optional" } ],
  "moves": [ { "from": "path", "to": "path" } ],
  "deletes": [ { "path": "path from the repository root", "sha256": "hash of the file content that was read" } ],
  "open": [ "what is still prose, with the file it concerns" ] }
```

- `find` occurs exactly once in the file as it is after all earlier edits of the same list and of the lists named in `after`.
- `after` holds the names of other lists without `.json`.
- `complete` is false as long as `open` is not empty.
- A list is applied as moves, then edits, then deletes. Its deletes happen after all its own edits and before the next list.
- `deletes` names files only, each one by itself (a folder is listed file by file). `sha256` is of the file's bytes in the tree as they were read (`shasum -a 256`), so earlier edits do not count and a newer file is never deleted unnoticed. Whoever applies a list compares every hash before changing anything.
- The check reports a delete whose file is absent or hashes differently (the file then stays), an edit or script that changes a file after its delete, and every file that after all edits still refers to a deleted one (`mod` and `#[path]` mounts, TypeScript imports, `include_str!`/`include_bytes!` and other path texts, package script entries). By default only the code and manifests (`Cargo.toml`, `package.json`, `project.json`) of the plugin or module that holds a deleted file are searched; `--all-references` searches the whole tree, including other JSON files, takes minutes and is run once before applying. Not searched: comments, Markdown, the ticket folders, dot folders, build output (`node_modules`, `target`, `dist`, `units`, `🗑️generated`) and JSON data files over 4 MB (except `package.json`).

## New `DrawingCommand` rows

The row order in `E/🦀️.rs` is the binary number of a command, so new rows go after today's last row (`newDrawingAnswer` since new-drawing is applied). Every plan finds this one line and replaces it with the same line plus its own rows below:

```rust
        "newDrawingAnswer" as "new-drawing-answer" => new_drawing_answer::NewDrawingAnswer,
```

The order of the new rows among themselves is final once phase B is applied. Bytes that contain a new command may be recorded only after that.

The sample list in `E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs` is compared row by row with the command table. A plan that adds rows there also adds its samples and ids directly below those of `NewDrawingAnswer`, in the same order as its rows.
