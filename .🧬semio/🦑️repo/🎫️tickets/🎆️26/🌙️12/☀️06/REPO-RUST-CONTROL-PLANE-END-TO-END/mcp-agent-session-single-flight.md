# Native MCP Agent Session Single Flight

The native MCP build runner previously released the session cache lock after a miss and launched `repo session open` before publishing the result. Concurrent first requests for the same agent identity could each open a session and create separate attribution records. The current stdio client binds its repository root for the connection. The runner now keys its single flight by that root and the exact session argument vector.

The runner shares one successful session and retains it for later calls. An overlapping native open failure reaches the attached callers, and a later request can retry. If the opener's own cancellation interrupts the child, another active request can take over. A waiting request checks its own cancellation and can leave the flight independently. The native process still owns the start, cancellation and reaping of the session-open child.

`🔌️mcp/🔨️build-runner/🦀️.rs` integrates the single flight. `agent_sessions.rs` owns the concurrency boundary. The adjacent `agent-sessions.json` and `agent_sessions_tests.rs` exercise it through neutral inputs. The ticket's `mcp-agent-sessions-proof.py` checks the same identities and overlap outcomes using SQLite and links the current Rust leaf against authenticated retained dependencies.

Repo capacity run `20261217T043039742Z-61826-fwelwx` exited 0 with a 384 MB reservation. Three Rust tests passed. SQLite agreed with five identity vectors and three overlap outcomes. The same reservation linked the current MCP library and wire server and passed the prior native stdio remote-cache discovery and JSON report check with Ajv. The session concurrency fixture exercises the exact runner leaf with an injected opener. The installed MCP generation was outside the proof.
