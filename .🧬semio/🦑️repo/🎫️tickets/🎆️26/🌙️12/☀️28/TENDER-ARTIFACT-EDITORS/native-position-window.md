# Native Positions previews and editing limits

Values beyond the draft limit display a bounded preview and a specific editing limit in English and German. The same explanation is exposed as the cell’s accessible description. Preview truncation stops at a UTF-8 character boundary. Editable fields still hold their complete values and use a shorter presentation when idle. Rendering a preview leaves the document intact.

An imported position ID can reach the 1,024-byte command limit, while text arguments in the native UI admit at most 512 bytes. IDs between those limits caused the entire Positions table to fail assembly when the first cell attempted to publish an edit argument. The table now checks the lesser of the command limit and the live UI capacity before publishing an action. Other cells remain editable. The document-wide read-only heading derives its threshold from the active document limit.

The indexed table reads row and column offsets from the host, materializes only those visible cells, and publishes the full logical row and column counts for scrolling. An unhosted first paint defaults to at most 48 rows and eight columns, with lower limits possible under the host’s node budget. The new native test creates 1,000 logical positions and checks window metadata and materialization bounds. Snapshot JSON parsing still traverses the full document on each Positions render. The test checks bounded materialization and has no timing assertion.

The language-neutral fixture covers an oversized description, a 514-byte position ID, a UTF-8 clip boundary and a 1,000-row viewport. A focused rustc harness extracted the actual cell function and compiled it against stubs of the native UI primitives, including a 512-byte argument check. The original source failed and the current source passed. The independent JS fixture check used Lodash’s Unicode string handling and Node’s UTF-8 byte length. It passed. The full Hub tests and installed UI remain separate verification steps.

The integrated native Hub run subsequently passed all three viewport and clipping checks, including the 1,000-row test with actual framework bindings.
