# One fewer copy during PDF attachment Save

The normal embedded-file lowerer now borrows the snapshot attachment bytes when creating the Flate stream. The stream constructor still performs the existing conversion into paged storage. Before this change, the lowerer made an extra contiguous Vec copy whose only consumer borrowed it for that same conversion. File-specification aliases, PDF stream filter, file size, filename, MIME, description, relationship and dates use the existing lowerer.

The detached Rust regression compiles the exact lowerer and stream helper with an instrumented byte owner and independent Node Buffer reference. The old code made one extra copy in every case (`20261228T063124977Z-15431-eemt76`). The mounted methods remove that copy and pass all six size and metadata cases (`20261228T063148967Z-17573-1gw1km`). The scoped diff check passed (`20261228T063148962Z-17574-tztufk`).

The harness abstracts the paged storage and document writer. This proves calls, payload identity and metadata, not actual browser Save throughput or current package linking. The large import's retained schema and per-turn grant remain separate from this Save allocation.

The source carve places the stream helper and lowerer in different packages. The helper is exported across that boundary and the detached test also compiled and invoked it from a second crate in `20261228T064239891Z-73658-snnnzh`.

[Regression](pdf-attachment-lower-copy-check.cjs), [neutral cases](pdf-attachment-lower-copy-cases.json).
