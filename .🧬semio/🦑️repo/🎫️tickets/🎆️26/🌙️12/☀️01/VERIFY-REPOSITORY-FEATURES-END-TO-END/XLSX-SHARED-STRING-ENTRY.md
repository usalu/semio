# XLSX Shared-String Entry Cursor

The retained entry cursor drives the existing shared-string table lookup, then appends the selected entry's recursive revision to the caller's existing stream. It reports required path bytes, frames, or work budget, and leaves the stream unchanged when no relationship or entry exists.

The isolated harness extracts the production table and recursive hash cursors and stubs relationship, path, part, and child selection. One Rust test passed, comparing a prefixed stream to a direct recursive hash while resuming through one-unit grants, growing path and frame buffers, and testing absent relationship and absent entry. The fixture inputs and generator remain alongside this evidence. Full integration with real relationship and part selectors remains to be verified by the parent task.
