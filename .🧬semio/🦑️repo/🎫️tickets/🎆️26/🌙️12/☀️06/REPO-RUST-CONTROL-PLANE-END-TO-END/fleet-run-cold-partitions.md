# Fleet run cold partition latency

Run 20261217T060012102Z-34741-xgy20c promoted the door and several kernels before cache health prevented the requested remote operation. A terminal cache-health refusal does not establish that the worker ran the command.

The operation catalogue assigns fleet to the runtime kernel. The sealed trampoline selects every kernel when a kind is declared nested: ⌨️command/🧭️selection/🟦️.ts:13–25,49–52 and 🏛️sealed/🚦️trampoline/🟦️.ts:84–85. It promotes missing/due partitions and pins a coherent group before starting the door (:130–174). This protects children that invoke other Repo kernels; a named remote operation inherits that broad classification. A missing cold kernel therefore causes work unrelated to the eventual health check.

A native ingress still needs to preserve consent, the replica cut, authenticated cache and worker eligibility, cancellation, bounded budgets, one execution after acceptance, and publication receipt custody.

## Named fleet partition plan

The sealed startup route now requests the door and runtime kernel for an explicit `fleet run --on=<worker>`. Automatic placement retains all kernels, since it can start a local Repo command on an eligible refusal. Explicit promotion still prepares the whole generation. The partition selector and the operation parser share the same control scan, including repeated target selectors, split values, values that resemble a switch, and the literal tail after `--`. The launcher disables local fallback in the scoped child environment. An inherited pin lacking the required kernels now refuses before starting a promotion.

The red proof `20261217T061725646Z-48926-g2po0q` requested ten partitions for `fleet run tools verify rust --on=g1-m17`. The 384 MB proof `20261217T062400901Z-53642-5j5exh` passed thirteen selector and fleet command tests and four sealed startup tests. The sealed integration fixture wrote a compatible door and runtime snapshot, launched the door once with the pinned group and the original arguments, and preserved its exit status. Reusing the same two-partition pin for automatic placement failed without promoting the missing kernels or launching a second child. This proves partition selection and sealed process behavior on macOS. Installed latency, real worker execution, and Linux and Windows execution need release qualification.

The prior cache-health refusal occurred in the requester before any worker action was created. The new partition plan preserves the existing remote client and its cache, authentication, and worker checks. [Fleet qualification evidence](fleet-readiness-observation.md)

The broader sealed trampoline and retention check passed 31 tests and 381 assertions in `20261217T062454701Z-54374-fjl0hc`. The installed cache status still returned three HTTP 503 results, and the later source-level health probe returned a connection failure. [Cache probe evidence](fleet-cache-health-provenance.md)

## Independent changes

- The dashboard again sends every declared service prerequisite to its daemon. The recurrence failed six of eight isolated cases before repair. The exact Rust probe and SQLite oracle passed all eight afterward. [Dashboard service prerequisite proof](dashboard-service-readiness-authority.md)
- MCP now reports a `plan_task` response as successful only after validating the complete inline plan and its task IDs. Eight Rust and Ajv cases passed, along with a native stdio regression. Full generated task-pattern negotiation remains outside the proof. [MCP task plan verification](mcp-inline-task-plan-results.md)
- The managed local fallback stores the last 6,000 UTF-16 units per stream in fixed 24,000-byte rings, preserving valid character boundaries. Seven tests and the independent decoder and schema checks passed. [Managed fallback output verification](managed-fleet-local-output-bound.md)
