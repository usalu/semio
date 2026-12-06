# Rust control plane progress, 5 December 2026

## Verified outcomes

The registered 1face312a068 candidate passed public macOS qualification. Median process times were 6.28 ms for help, 7.68 ms for version and 10.56 ms for the MCP dry run on this host. A real English dashboard task launched and passed a Go test. It spent 755.6 seconds waiting for capacity and 8.2 seconds executing the runner. These timings describe individual commands and one job.

The optimized Linux ARM64 build from the same source took 13 minutes 43 seconds. Its isolated Linux guest completed the qualification workload in 9.84 seconds, with both process and virtualizer exiting successfully. The suite covered 64 tool registrations, real MCP pipes, two OCI workloads, and Stage, cache, Go and fleet checks. A stale test expectation for the checkpoint field initially failed. An independent Python reference now checks that field, and the same executable passed on replay.

The Rust MCP resource handler now moves the owned response into the serializer. The full crate passed 41 tests. A 256 KiB resource required 256 KiB less cumulative allocation after accounting for the empty-response control, with equal wire responses. The dashboard now retains a selected worker when the user requests its test form before command discovery completes. Both languages passed targeted lifecycle tests. A real German keyboard transcript also shows one shortcut opening the form with g1-m02 prefilled while discovery was still running. This run took the immediate form path. The driver initially timed out because it required the pending message even on that path. The revised driver passed. It pressed the shortcut once before the inventory was published, checked the prefilled form and empty task list, then matched the submitted dashboard task to the public run by PID, command and exit code. This live attempt returned HTTP 503 with a localized retry interval and exit 2. Evidence is in 🗑️generated/routes/enrolled-keyboard-hplr2z19. Fleet placement ranking has independent vectors and 154 passing assertions across 10 tests.

## Successor macOS qualification

The concrete e8bcdda6eb91 macOS executable b9e8dbbd9b95 passed 11 planner groups, 18 control-interface checks and 7 extra checks. The extra checks covered startup, MCP initialization, placement, default Stage and Stage Cargo, fleet output streaming and checkout continuation. Median process times for the frozen executable were 7.60 ms for help, 8.06 ms for version and 10.32 ms for MCP dry run. The installed launcher remained on the previous active generation during these comparisons.

On the keyboard, the standalone dashboard f946e656bb26 showed 18 workers in German and 36 tools in English. A real English Go task completed in 99.42 seconds overall. The managed runner reported 51.526 seconds waiting and 1.527 seconds running, using runtime source 6fa02b1a0e33. These checks use the frozen dashboard and exact registered e8bc frontend. Worktree changes after the freeze are qualified separately.

The matching e8bcdda6eb91 Linux ARM64 executable 1a57394c2aa3 passed the isolated Ubuntu/OCI guest suite in 11.61 s, including 64 MCP tools and two containers. The e8bc Windows build is queued. A later source, 9d433f7208eb, sealed 573 matching inputs and reached optimized macOS compilation.

## Changes qualified after the successor freeze

The next integrated debug CLI, 36e656892321, passed the official MCP SDK’s real stdio ticket lifecycle and root negotiation. It contains the owned tool/prompt responses and the fleet test receipt changes. The independent fleet suite passed 6 tests and 159 assertions, including both locales, wire responses and cancellation. The strict four-root TypeScript check passed with stable input hashes and zero diagnostics. The independent standalone dashboard, 4b7f98271519, passed both keyboard smoke checks. See [handler allocation measurements](mcp-owned-tool-and-prompt-responses.md) and [dashboard lookup measurements](dashboard-source-owner-index.md). A separate provisioned Go keyboard test demonstrated active cancellation and an exit-130 daemon receipt. Queued cancellation is still open.

## Release work and known limits

The memory warden interrupted the previous registered macOS release (5352fdc3e55f, exit 137). A replacement release acquired a 3584 MiB reservation. Its e8bcdda6eb91 source snapshot sealed with all 548 tracked inputs matching and reached optimized compilation. The previous macOS/Linux candidate remains distinct from this successor. The 1face Windows cross-build completed. The 48,599,040-byte PE (SHA-256 929c1b0de351cf6a018f3fcb73ddd7f813e4a8d229337ed59a4649200ab4f3ce) passed independent artifact and executable structure verification, including 256 first-party package identities. The available Windows worker still reports execution unavailable, so runtime tests remain open. After the last source reader exited, retiring that exact snapshot returned 1,501,208,576 bytes; e8bc Linux compilation has started. The successor has an independent source lease and matching frozen target plans for 439 Linux and 435 Windows compilation units. A separate private dashboard cancellation fixture passed 16,018 assertions and reached source materialization, then the tracked job exited before a queue marker. A provisioned Go fixture is being used to test queued cancellation. A Windows guest runtime receipt, accepted live remote task and final activation remain outstanding. Some routes still involve the provisioned TypeScript/Bun implementation.

At the 10:39 CET check, all four agent slots were running, including coordination. The host exposes ten logical CPUs and 16 GiB RAM. Its one-minute load was 8.14. Admission reported 1606 MiB spare for a 3584 MiB Windows request. A live fleet attempt reached a worker offer and refusal, then CAS returned HTTP 503. These conditions make Windows and remote acceptance timing uncertain.

## Next milestones and estimates

The successor macOS build and its public checks have finished. A previous optimized Linux build took about 14 minutes after admission. Neither timing includes a new capacity queue or release retries. All three keyboard checks against the published macOS candidate have passed. Windows runtime and actual remote acceptance require independent receipts before an end-to-end date is defensible.

## Development speed priorities

1. Measure submission, admission, execution and verification separately for each task. Use queue delay as a scheduling metric. The observed Go job waited over 90 times its runner duration.
2. Share immutable compiler outputs across compatible source snapshots. Key them by transitive inputs, toolchain, target, profile and feature set. Track verified cache hits and miss reasons and retain leased artifacts until the last consumer exits.
3. Put localized CLI, TUI and MCP behavior behind the same schema and native handler. Drive all three from language-neutral contract vectors. Qualify affected handlers on each change and reserve the complete platform matrix for published candidates.
4. Maintain one machine-readable qualification matrix keyed by source and binary digest. Record platform, test, evidence, queue reason and retry eligibility. Agents can claim missing checks and resume after interruption without repeating successful work.
5. Preflight remote CAS and worker readiness, with bounded retries and typed failures. Start eligible local work when remote acceptance is unavailable. Track signed remote acceptance separately from a successful local fallback.
