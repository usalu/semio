# Bounded document archive capture preflight

The live `ReadDocumentArchive` dispatcher calls `ChildComposition::document_archive_bounded` with the unchanged whole-command bound. That method now creates one `ArchiveCapture` from the exact Store revision, Store generation, child generation and document incarnation before collecting members. It checks the same authority after member collection, before it begins the expensive Store snapshot pair, and consumes it when accepting the final pair and members. A changed frontier returns the existing document-changed fault. If both checks pass, the existing capture and size-limit behavior is unchanged.

The existing schema-backed frontier cases now exercise a change during member collection and a change after that preflight. The former must not start Store capture; both must refuse final acceptance. The independent AJV and SQLite oracle passed all seven cases. Tree-sitter parsed both changed Rust files. The actual Rust unit test `archive_frontier_matches_schema_cases` is pending the governed native lane, and no integration/browser test was run.

This remains a single-call future: dropping it abandons its in-call values, but no resumable cross-turn task, retained source lease, cancellation command, page offer, or physical reservation is introduced. It does not lift the 8 MiB save limit.
