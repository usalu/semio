# Raw actor command pages

The canonical reactor receives the command cursor and a raw byte slice
in stageCommandPage. The shard RPC and the direct browser-child lane
already used that field. Commands and both original-media callers
previously also constructed a full fixed 4 KiB BigInt record per page,
including for a short final page. The ingress type no longer constructs
or transports that unused second representation. The Uint8Array remains
an independent copy, so changing a caller's buffer after packing cannot
alter a staged or retried page. Actor return records use their separate
typed fixed-page protocol.

An independent Node Buffer oracle tested byte-for-byte reconstruction
across a full-page boundary after overwriting the caller's source. The
shape test failed before the change and passed afterwards. The same
Bun process workload recorded a seven-sample median of 14.774 ms
before and 0.126 ms after for 256 pages from a 1 MiB Load command.
This measures construction only. It excludes worker RPC, native ingest,
archive loading and reconstruction.

The two focused packing tests, 34 Bun tests covering signed media and the
existing archive cap, and 10 focused input/media component tests passed.
Scoped strict TypeScript for the three affected production entries passed.
The broader ad hoc suite also encountered three cases for a concurrently
unpublished original-text source selector and refusal helper. The raw page
change did not alter selector or retirement behavior.

The browser command cap remains unchanged. The separate exploratory
Copy probe records three red rows for its candidate high ceiling. The
default probe asserts the current cap. The existing Native WGPU writer,
browser synchronous whole-archive encoding and archive member release
ownership are separate open boundaries. See `📓️28-copy-command-transport-audit.md`.


The later clean focused rerun covered all 15 renderer cases after the
separate original-text source selector repair reached live.
