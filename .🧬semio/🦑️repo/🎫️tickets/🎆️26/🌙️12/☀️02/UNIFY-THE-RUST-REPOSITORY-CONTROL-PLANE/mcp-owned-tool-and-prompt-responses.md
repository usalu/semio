# Owned Rust MCP tool and prompt responses

The synchronous Rust tools/call and prompts/get routes now move handler-owned content strings into their wire responses. An already-trimmed structured JSON object keeps its allocation. The task registry stores the projected result when a task settles, so later readers can request it repeatedly. Whitespace, scalar wrapping, null and omitted fields retain the shared contract.

The pre-change Rust allocation-identity test failed. The amended crate passed all 42 tests. The official MCP SDK and Ajv independently passed 23 tests and 45 assertions. The registered live dashboard keyboard check is recorded separately in successor-worker-intent-release.md.

A standalone allocator probe used each compiled MCP library, a real initialized session, registered tool and prompt handlers, and Python's JSON parser. All 12 wire responses matched the reference. The table shows cumulative allocated bytes in the dispatch of a response with a 256 KiB text value. The tool also returned the same value inside structured JSON. Timings and peak memory were outside this measurement.

| Method | Original | Candidate | Savings adjusted for empty control |
|---|---:|---:|---:|
| tool | 5,515,949 | 4,991,709 | 524,288 |
| prompt | 2,894,581 | 2,632,525 | 262,144 |

The combined CLI 36e656892321 passed the official SDK stdio ticket lifecycle and root negotiation tests, including open, close, reopen and one ledger checkpoint probe.
