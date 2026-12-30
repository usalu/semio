# PDF import reverse mapping

The authoring ImportPlan now initializes the already-required source-sized positions vector to None, then fills each picked source index once with its first destination. Earlier index validation still runs before indexing, so invalid picks continue to be refused. Time falls from repeated source-page × picks scanning to O(source pages + picks), using the same single positions vector and no additional map. Existing u32 conversion and first-destination semantics are retained.

Schema-first neutral cases pdf-import-position-cases.json passed AJV and the independent SQLite MIN(position) oracle in pdf-import-position-oracle.cjs: reordered, repeated source pages, excluded pages and an empty selection. A focused Rust unit test was added alongside the private helper. Rust compilation and the full PDF suite have not run, because a release admission was active and no competing compiler was authorized.

This does not make ImportPlan fully incremental: page cloning, resource scanning and other work in its constructor remain. It does not fix the thumbnail action payload limit.
