# Concurrent 2D part-field changes

The part inspector now emits one typed `ChangePart` field transition with the observed and replacement values. The mutation checks and updates only that field against the current part, so independent edits and quantity changes survive; undo reverses only the guarded field. All inspector properties are covered, along with outline, holes and group. JSON payload and aggregate schemas, TypeScript, Protobuf, GraphQL and history targeting were updated without a legacy payload. Quantity continues to use its existing guarded mutation.

The language-neutral fixture covers concurrent priority and spacing, stale same-field changes, optional label clearing and sibling-preserving undo. `nest2d-part-field-check.py` extracted the real Rust transition and exercised all 14 fields forward, backward and against stale inputs; its SQLite reference independently checked the combined fields, conflict, clear and undo. Added native mutation text/binary round trips and a live held-copy rebind regression, which remain unrun during the release. `repo limits --language=en` over the full Nest plugin reported zero over; the 2D main crate is 261,631 / 262,144 source bytes.

The extracted driver does not exercise the Rust derive macros, full codecs, or production editor event route; the added managed tests and workspace build are required to verify those integrations.
