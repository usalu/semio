# Control plane progress · 5 December 2026, 20:32 CET

## What works today

The Rust candidate produces the same public tree output as its predecessor on the measured fixtures. Across four alternating runs per executable, the median for listing 105 folders fell from 95.68 to 21.46 ms and listing 4,005 files fell from 131.84 to 118.80 ms. On the live checkout one folder-only run fell from 32.20 to 26.42 seconds with all 93,615,638 output bytes identical. A whole-checkout negative fuzzy search took 35.77 seconds, previously 30.81 seconds. Directory acquisition accounts for 28.26 seconds on the latest run. The timings under concurrent load make a blanket speed claim premature. [Inventory tests and measurements](indexed-bundle-identities.md)

The native cancellation path for a configured loopback scheduler passed against a real scheduler and submitting client in English and German. Interrupting the command after one request exited 130 in 54 ms. The human dashboard previously passed bilingual keyboard and fleet reconnect checks, with its first fleet view appearing in about 84–91 ms for 384 workers on the tested candidate. [Cancellation](native-remote-execution-cancel.md) · [Dashboard](dashboard-5aadd-keyboard-qualification.md)

## Problems found and fixed

Repeated bundle and parent-path allocations inflated inventory work. On 8,823 normalized paths the parent routine now allocates zero times, down from 52,571. A silent graph wait turned out to be active owner inference. Worker status now exposes its PID, phase and progress. A queued capacity message that printed an undefined reason now gives the actual lane decision in both languages. A Rust inference error prevented the combined CLI from linking. The fix passed the real public cancellation and inventory tests. Tree JSON previously constructed the entire serialized string before printing. The streaming writer passed its two focused tests, including preservation of sink errors. Public memory, output identity and closed-pipe checks are next. [Graph diagnosis](graph-slice-pool-wait-audit.md) · [Capacity fix](capacity-lane-wait-report.md) · [Tree writer audit](tree-output-stream-boundary.md)

## Resources and forecast

All four available agent slots have assignments covering integration, optimized release qualification, native scheduler operations and a read-only cross-platform audit. At 20:32 CET the host reported 6,777 MB available of 16,384 MB, 2,523 MB swap in use, load average 9.27, eight running capacity entries including three idle reservations, and one waiting build. Only 4.8 GiB remained free on disk. Managed reclamation was running. Running duplicate compilers would compete with the same linker, memory budget and disk. This snapshot does not measure per-core CPU utilization.

The current release cut has 770 verified source paths. Its source-boundary checks passed for macOS, Linux and Windows. Optimized macOS compilation is active. Linux execution and Windows compilation follow on this cut. Native Windows execution still requires an enrolled Windows runner. The next local checkpoint is the public streamed-output comparison, estimated 10–30 minutes from admission on a warm build. A delayed memory grant or linker retry can extend that window. The release and subsequent cut also need to pick up fixes made after capture. Remaining script-backed operations and native Windows runtime coverage make a finish date for the full migration unreliable.

## How to make future agents faster

1. Make one immutable, content-addressed source capture and one linked binary shareable by all consumers of that revision. Key qualification receipts by source, target, profile and fixture. Invalidate only the affected receipts. This keeps simultaneous edits from invalidating a result halfway through and avoids duplicate links.
2. Give each public operation a small language-neutral contract fixture and an independent oracle. Exercise that fixture through the CLI, MCP and TUI wherever they expose that operation. Record which implementation actually handled it so a successful script fallback cannot accidentally certify Rust coverage.
3. Track startup, time to first interactive frame, query time, peak memory and output identity on a stable corpus. Sample whole-checkout runs separately. For expensive recursive walks, investigate a locally persisted index maintained by filesystem events, with explicit recovery after missed events. Validate it against a fresh traversal before using it for queries.
4. Schedule scarce native runners and linker slots by measured resource use. Publish owner, queue reason, phase, heartbeat and cancellation status in the same public operation used by humans and agents. A persistent Windows runner that executes the same archived fixture closes a gap that cross-compilation cannot measure.

