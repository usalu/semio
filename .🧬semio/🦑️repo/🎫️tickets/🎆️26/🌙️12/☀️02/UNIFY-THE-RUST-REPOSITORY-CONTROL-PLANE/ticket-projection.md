# Ticket Summary and File Projection

Rust and Go project the stored ticket summary or the latest nonempty closing summary. An absent summary stays null. The shared lazy file resolver reads recorded interactions, normalizes path separators, retains the first record for each path, and returns a non-null list. Recorded identifiers and URIs take precedence. Path-only records receive a `file:<path>` identifier and a URI in the selected workspace. The projection preserves files that have been removed from the live tree.

The mounted Rust CLI suite passed all five tests, including the shared ticket fixture, and the GraphQL, filesystem, and schema suites passed 17 tests. The targeted Go CLI suite and its five new projection cases passed. Graphql-js independently matched all five expected responses against the served schema.

The full standalone Go CLI suite reached an existing hook case whose root guard rejected resolution of the checkout in a background goroutine. Repository-managed test invocations remained queued on the project-graph worker and were canceled after the targeted native checks passed. After the MCP task module landed, the rebuilt Rust executable matched all ten shared ticket command vectors on the scoped filesystem fixture.
