# Dynamic metadata planner projection

The adapter compiles the actual `dynamic-array-metadata.rs` source after removing framework derive attributes. Two Rust tests passed: missing metadata part creation, dynamic-record reuse and rollback; and appending after unrelated metadata, rejecting a second cell reference, then restoring the original metadata root exactly.

The projection supplies simplified stand-ins for XML nodes and namespace lookup, worksheet traversal, OPC ownership and typed diff application. It does not execute the repository XML parser, retained mutation pipeline, package encoder, framework derives, or full application undo/redo. Those normal native tests remain necessary. The independent ElementTree/XlsxWriter fixture oracle provides separate XML-format checks.

To repeat, run `dynamic-metadata-projection.py` with an output directory, compile `dynamic-metadata-projection.rs` with `PROJECTION_DIR` set to that absolute directory using `repo tools exec --light rustc`, then run the test executable.
