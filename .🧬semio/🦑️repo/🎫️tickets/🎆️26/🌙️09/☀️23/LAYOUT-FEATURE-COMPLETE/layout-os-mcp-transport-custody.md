# OS MCP transport custody during the Layout release

Read-only sample on 2026-12-27 at 16:27–16:28 UTC. The active Layout native release was `20261227T153541618Z-6673-5dynf4`. Its WASI Cargo log was still receiving compiler artifacts at 16:27:59 UTC.

| Transport | Parent repo process | OS MCP child | Shared lease task | Warden reservation | Observed Warden charge |
| --- | --- | --- | --- | --- | --- |
| 1665 | 1658 | 66866 | 170595 | 681 MiB | 1,512 MiB |
| 2575 | 2574 | 66740 | 167709 | 681 MiB | 1,351 MiB |

Both repo processes have the live Codex parent PID 1494. The transport and target process states were sleeping, with live child connections. `repo capacity status --json` listed each transport as an admitted `interactive-service` in session `a3fba9d52db0.af3iyyie0m`. `repo leases status --json` reported two distinct task records holding shared custody of the same `native-fixed-image` resource in `cargo:published-reader`. Both standing records were progressing at 16:27:48 UTC. 

`repo fleet status --json --section=runs --limit=100` attributed both processes to agent `codex-10d307e4` and that same session. At 16:28:19 UTC both were blocked on `interactive-service` capacity and held their current implementation. The implementation heartbeat was transiently silent for PID 1665 and progressing for PID 2575. The report identifies the transport and agent session. Its fields do not establish which desktop tool connection owns each transport or whether any MCP request is currently in flight.

The transport pairs share a launch context and artifact image. Each still owns a separate live capacity grant and standing read lease, and neither is orphaned. Those facts rule out eligibility for the repository's leaked-process collector. There was no maintenance action against either transport.

Implemented collector rules confirm this distinction. `leakedServerOwnerV1` follows repo launcher parents to the live client. The decision table also keeps any process covered by a live grant, including a candidate with a stranded capacity wait. See [the collector decision table](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧹️leaked-processes/🟦️.ts#L15-L24) and [the stdio owner lookup](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧹️leaked-processes/🟦️.ts#L30-L40).
