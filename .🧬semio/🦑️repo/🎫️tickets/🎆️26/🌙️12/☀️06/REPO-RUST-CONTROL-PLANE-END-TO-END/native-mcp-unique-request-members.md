# Unique Object Members in Native MCP Requests

The native MCP request decoder previously let the JSON map choose the final occurrence of a repeated member. In run `20261217T064413191Z-69780-4zcnn1`, a raw `remote_cache_status` call carrying both `language: en` and the escape-equivalent `lang\u0075age: de` succeeded and the fixture child recorded a German invocation.

`🔌️mcp/🚦️routing/🦀️.rs` now uses `request_value.rs` to build the decoded request in one pass. Each JSON object checks its own decoded member names before inserting the value. Repetition yields JSON-RPC `-32600` and an untrusted ID of `null`, before registration or handler dispatch. The error omits peer-provided member names and values. The existing byte and depth checks still run first. The client-roots response handler ignores envelopes containing a method.

`🔌️mcp/🧪️tests/🧫️fixtures/request-member-uniqueness.json` contains raw wire cases. The exact-source harness `remote-cache-status-mcp-proof.py --check-unique-members` uses Python's JSON object-pair hook as the independent oracle and checks responses and child traces. Run `20261217T064511686Z-70526-es71k7` passed all six cases, including escaped duplicate names, duplicate methods and IDs, duplicates inside arrays, repeated names in independent objects, and a valid explicit language. Each rejected case left the child trace empty.

Run `20261217T064525917Z-70749-5oryq0` verified ordinary structured remote-cache calls against the published schema with Ajv. Python checked all 18 event digests and routed payloads. Both green runs used Repo admission at 384 MB and authenticated retained Rust dependency archives. Verification linked the live MCP source and its fixture probe. The host-installed generation was outside this proof.
