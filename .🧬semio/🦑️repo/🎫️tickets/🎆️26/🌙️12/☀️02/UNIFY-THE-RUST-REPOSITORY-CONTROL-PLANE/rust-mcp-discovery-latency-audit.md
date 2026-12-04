# Rust MCP discovery latency audit

On this macOS ARM host, ten fresh public `~/.local/bin/repo mcp codex --repo <checkout>` processes took a median 8.63 ms from before spawn to the initialize response (first 42.47 ms; remaining 8.29–9.13 ms). The installed Mach-O SHA-256 was `33cd26f12e1bde2279da7c156a3abb2b0b2982ebd6f40f1fef2a488ff1f07a0b`. This is a bounded warm observation under concurrent activity, not a percentile or a source-attribution profile. The installed artifact was not rebuilt from the inspected source in this audit.

One long-lived stdio session, after initialization, returned 78 tools across two pages: 64 tools, 308,188 bytes and a 4.37 ms median (12 observations, 4.25–4.65 ms); then 14 tools, 55,937 bytes and a 1.24 ms median (1.20–1.27 ms). Warm ping median was 0.018 ms. Measurement starts before writing the JSON-RPC request and stops after reading its newline, and includes client pipe I/O and server work; parsing the reply is outside the interval. The first page in the initial listing took 4.76 ms and the second 1.38 ms. The two-page warm total of approximately 5.61 ms is the maximum possible saving from eliminating all discovery work, not an estimate of any particular proposed change.

## Source evidence and recommendation

The largest measured warm discovery operation is the 308 KB first `tools/list` page. `🚦️routing/🦀️.rs:102,114–125` constructs a new `J` for every item on the requested page, and `📨️protocol/🦀️.rs:216–233,286–292` recursively clones schema fields. It does not render the entire registry per page: `skip` and `take` precede `map`. Cache immutable per-tool canonical JSON at registration, then assemble only the selected page with borrowed pre-rendered bytes. Preserve sort order, cursor behavior, Go-compatible escaping, nesting and size checks, and registry mutation semantics. This avoids repeated schema tree construction but cannot avoid copying bytes onto the wire.

`🚦️routing/🦀️.rs:282–305` serializes `result.text()` into a separate response string, validates nesting over that string, and compacts the entire response for the event. `📡️event-log/🦀️.rs:98–125` parses each event payload as a `serde_json::Value`, compacts it again, renders the full event with an empty hash for SHA-256, then renders it again for storage. `🔏️digest-and-json/🦀️.rs:16–20` additionally copies the hash input for padding. These are multiple full-response passes and allocations on the synchronous path before the response is emitted. Use a validated internal event input for server-produced JSON, retain the public validation boundary for untrusted events, compact only once, stream canonical event bytes into incremental SHA-256, and reuse the serialized event buffer when appending the final hash. Maintain atomic batch admission and exact event-chain bytes. Profile each step independently before deciding order; the measurements here do not isolate schema serialization from event hashing or assign a claimed saving to either.

Initialization is a separate, larger end-to-end warm cost (8.63 ms median including process startup); this sample does not isolate binary load, registry construction, worker creation, or handshake, so no startup component can responsibly be ranked from it. Record phase timings or take a bounded CPU sample on a source-matched optimized build before targeting that path. Validate any change with byte-for-byte paginated responses and event-chain vectors, including invalid public event inputs, and repeat this same warm process and request measurement.

## Routed event normalization

The native router already compacted request, response and received-notification payloads before submitting them to the event log. The log validated and compacted the same bytes again. Routed events now share the public log's JSON validation, atomic admission, byte and count limits and hash writer, and reuse the normalized bytes. The public commit entry point still accepts and normalizes arbitrary valid JSON. All 37 crate tests passed, including a comparison of both log paths against seven exact event lines and an invalid second event that must leave the entire batch uncommitted. Python independently reproduced those seven lines and sixteen digest vectors.

Two scoped macOS debug MCP servers returned byte-identical complete responses across four launches per server and 24 warm traversals. Median first-page latency was 14.42 ms before and 10.98 ms after. The second page measured 1.62 ms and 1.21 ms. These timings cover the scoped server and pipe round trip. A separate byte-scanning experiment accelerated one synthetic input but slowed three others, so the existing character-based compactor remains in use. The optimized installed measurements still require the release build.

[Paired response and timing results](🗑️generated/mcp-compact-page-pairs.log) · [Native test results](🗑️generated/mcp-compact-direct.log)


## Retained MCP history

The MCP server formerly retained a structured event plus a complete serialized JSONL copy of the same history. It now stores each event once, tracks the exact committed byte count, and renders JSONL when a client requests a snapshot. Byte limits still apply to the wire representation including the hash and newline. Records are staged until the entire batch passes. The log is shared at the server level.

A macOS process retained 128 events with large string payloads. Median RSS just before requesting the snapshot fell from 54,432 to 29,696 KiB over three runs per revision (45.4%). Both versions produced the same 25,199,174-byte snapshot. A separate Python encoder and hashlib reproduced the complete snapshot digest. Four paired launches and 24 warm traversals returned identical MCP tool-page bytes, with warm median first-page timings of 10.64 and 10.50 ms. All 37 crate tests passed on macOS. Target-specific Rust metadata compiled for Windows x64 GNU, Linux ARM64 musl, and Linux x64 GNU. The integrated optimized release remains in admission.

[Long-history measurement](🗑️generated/mcp-history-final-memory.json) · [Wire comparison](🗑️generated/mcp-history-final-pages.log) · [Native crate tests](🗑️generated/mcp-history-final.log) · [Cross-target checks](🗑️generated/mcp-history-final-cross.log)


## Tool argument ownership

The MCP router used to copy the complete JSON parameter tree on decode and then copy the tool argument tree again at dispatch. The router now moves each value into its consumer. Missing and invalid argument behavior, task ownership, progress tokens and event recording remain covered by the existing protocol tests. The full crate passed 37 tests on macOS and metadata checks for Windows x64, Linux ARM64 musl and Linux x64 GNU.

For one 362,884-byte nested request with 5,000 rows, allocator calls fell from 160,160 to 80,148 and cumulative allocated bytes fell from 19,939,956 to 11,930,240 in the scoped debug server. A Python JSON and SHA-256 oracle verified what the handler actually received. The two revisions emitted byte-identical replies for omitted, small, large and invalid arguments. These totals count all allocations over the dispatch rather than measuring peak RSS or elapsed time.

[Four request comparisons](🗑️generated/tool-arguments-comparison.json) · [Native tests](🗑️generated/mcp-arguments-tests.log) · [Cross-target checks](🗑️generated/mcp-arguments-cross.log)

## Negotiated client roots and ordinary agent requests

After a client negotiated workspace roots, every incoming frame entered the roots response parser before request decoding. An ordinary request consequently allocated its nested JSON document twice. The transport now decodes requests first and consults the roots handler only for frames outside the request envelope. A client may reuse the server's outbound roots identifier for its own requests. The neutral negotiation fixture and the stdio benchmark both verify that direction distinction.

The before and after probes link the production MCP library and use a Python JSON client to initialize, select a root and send a ping with 5,000 structured rows. Subtracting the same session with an empty list, allocations fell from 60,043 to 40,032 and cumulative allocated bytes fell from 12,814,456 to 9,026,470. Replies were byte-identical across sizes and versions. These are allocator totals for scoped macOS debug binaries. All 38 native component tests passed.

[Client benchmark](compare-client-roots.py) · [Native stdio probe](measure-client-roots.rs)
