# Interactive service capacity triage — 2026-12-12

At about 15:31 UTC, repo fleet status identified PID 3940 as a blocked interactive-service owner waiting on a 2,048 MiB command grant, and PID 4268 as an admitted running interactive-service owner. Both have the same registered Codex identity and same OS MCP startup command, but distinct parent processes. The available owner records do not show either client to be abandoned; identical startup commands and a long capacity wait do not establish duplicate or dead ownership. Do not terminate either on this evidence.

The React owner separately waited on capacity. The warden-launched GC remained registered as active maintenance, and the shared compiler uploader remained live and protected its spool. No other small, proven inactive freeing path was identified. Host available memory was about 2.9 GiB with a 3.2 GiB floor and the scheduler reported about 2.3 GiB negative spare, so waiting grants are not evidence of unused memory.

This was read-only; no process was signaled or configuration changed.

## Detached installer flight — 16:40 UTC

The repository-owned installation-root reinstall.lock records PID 80281, matching the detached process chain 80281 → 80630 → 80731 → 80787. Its lock timestamp is 16:12:16 UTC and the adjacent reinstall.log continues to report its 2,048 MiB capacity wait. The native stale-contract admission source explicitly starts this machine-wide healing flight detached from the invoking terminal, session and signals, with no stdin; it holds the installation flight lock and records the outcome. Reparenting to PID 1 and the doctor orphan label are therefore expected and do not establish an abandoned earlier probe.

The installer was unadmitted at the sample and held no 2,048 MiB grant to release. The source documents Ctrl-C for an attached waiter, not a supported operator cancellation of the detached flight; no safe cancellation command or authority to identify it as unwanted was established. No process was signaled.

## Admitted installer recheck — 17:16 UTC

The same flight lock still names PID 80281; its live log now shows release Cargo compilation on cut 29c5bb197cd2 in lane q405c6f. There is no terminal reinstall result at the sample. The current native installation pointer still names generation 41da4a3ac5c4c4f7c20563c55ebec6aec3eb1493788f6f0631fca2bd594216e8, separate from the compilation. The log did not show a new generation activation at that sample; this does not prove all possible interrupted-publication outcomes.

The read-only scheduler status listed two OS MCP jobs and no installer ticket. The capacity interface exposes status and run, not a scoped stop for this flight. The detached launch deliberately has no caller session and the flight record names only holder pid and nonce, so the triggering caller cannot be attributed to this session on these records. No authenticated scoped cancellation or deprioritization route was established. The parent later observed host and Rust headroom rebound without manual action. No process, service or cache was changed.
