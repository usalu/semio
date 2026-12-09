# Status and Development-Speed Recommendations (2026-12-06 16:35 CET)

Earlier status: [claude-status-and-speedups-dec06.md](claude-status-and-speedups-dec06.md).

## Verified so far

| Check | Result |
| --- | --- |
| WASIp2 component (14:47 build) | 18/20 scenarios pass (all 2D/3D/5D editor+viewer lifecycles en/de, 3D translation, 5D checkpoint, import cancel, both renderer imports) |
| Browser core (12:00 build) | Verified bindings, Vite story builds, four Board sessions in Node |
| Puzzle TS test files | 37/37 |
| Native: ingress stall fix | pending crate 3/3, turn crate 17/17 |
| Native: typed capacity fault | `original-command-cursor` 2/2 |
| Native: retained parser batching | `semio-framework-pack-intrinsic` 20/20 (new per-node and constrained-stock bound tests) |
| Warden root-spare (exit 147) | 82/82 |
| Committed Puzzle descriptor | regenerated (intentional actions→commands refactor), byte-identical to fresh output |

## Remaining

1. Final WASIp2 rebuild with all guest fixes, then the 20 scenarios. The 2 constrained 2D imports should now fit: 1,311 items instead of 613k against a 64k stock.
2. Browser core rebuild and verify. The browser lane was wiped by a killed run.
3. Activation 2D/3D/5D. On hold: Claude Code reaped that run under memory pressure, and it may only be restarted on request.
4. Descriptor-consumer tests. They are unblocked at the Cargo-manifest stage and now wait on the graph read.
5. Ticket close: cleanup of `🗑️generated`, `ticket_close`.

ETA if no new infrastructure breakage: WASIp2 result about 19:30, browser about 22:00 CET.

## Problems fixed today (beyond yesterday's list)

- **Harness:** EAGAIN on non-blocking pipes (`guest-sync-output.mjs`, descriptor probe).
- **Probe:** stopped offering page 2 after an ack poll; read history before deferred reprojection settled; miscounted the final page.
- **Guest ingress:** equal-cost decode steps counted as quiet, so each turn ended after one value. Fixed with a stateless quiet verdict and a once-per-turn idle ledger.
- **Guest decode:** an unfundable step soft-refused forever. It now raises a typed `OwnershipLimit` fault.
- **Guest parser (root cause of the constrained failures):** it charged one item per micro-step, about 3 per wire byte, so 613k items for a 207 KB import. Paid steps are now batched: 1,311 items, 2% of the stock.
- **Warden:** SIGSTOP of a granted root made job-control shells report exit 147 (activation and actor runs). The warden now spares the root.
- **Capture:** the provider loader's ComputedImportSites had no roots, so the Cargo manifest check was refused repo-wide.
- **Descriptor drift:** an intentional refactor. The committed descriptor was regenerated.

## Resolved since 16:35

- Sealed loader: now launched from a content-addressed `<sha256>.loader.js` file ([report](claude-sealed-loader-file-dec06.md)).
- `semio-plugin-job-receiving`: 10/10, after three capacity-accounting fixes ([report](claude-job-receiving-dec06.md)).
- Closure-law: 9/9, with no exclusions ([report](claude-provider-capture-dec06.md)).
- Launcher: rebuilt from 1.0.0 to 1.1.0 (`minimumLauncher`). `~/.local/bin/repo` now links to the installed launcher.
- Sealed and closure tests after the loader migration: 10 of 15 pass ([triage](claude-sealed-tests-triage-dec06.md)). The other 5 fail for reasons outside the loader:
  - process-chain: nested sealed pin adoption in lanes.
  - sites: a peer is mid-edit.
  - artifact-plan: lane symlinks.
  - farm captured: host worker pool.
  - cpu-profile: unbounded Original under `test-file`.

## Resource use

- **Memory:** 16 GB RAM with swap nearly full. A Puzzle compile needs a 5 GB grant, and two at once get killed. Builds are serialized; agents run analysis and native crate tests (2.5 to 3 GB) alongside.
- **Agents:** 3 to 4 Sonnet agents concurrently, on independent problems. More would queue on the same capacity gate.
- **Wall-clock lost to infrastructure, not to Puzzle:**
  - live-tree source audits refusing finished builds (3×);
  - transient Cargo.lock mismatches (8×);
  - peer refactors breaking mid-build (3×);
  - seal and loader refusals;
  - my own `pgrep -f` self-match waits (2×, now a memory note).

## Clean long-term speedups

1. **Snapshot-stamped builds:** stamp the sources a build actually compiled (content digest of its snapshot), never re-audit the live tree afterwards. Three finished 2 h builds were refused by construction.
2. **Locked manifests as one transaction:** a manifest edit and its Cargo.lock regeneration must land atomically (a `repo` landing check), so `--locked` builds never see a half state.
3. **Shared, content-addressed compile cache across the fleet** (keyed by crate hash): the 2,000-unit Puzzle link is mostly unchanged between runs, and today every rebuild cost 2 to 2.5 h.
4. **Fast scenario loop as a first-class target:** the 20 WASIp2 scenarios run in minutes against an existing component. A `repo` target that rebuilds only the probe and reruns a named scenario would have saved several rebuild cycles.
5. **Cost-model tests for guest parsers and decoders:** per-item accounting bugs (3 items per byte) only showed up end to end. Bound tests on items per input unit catch them natively in seconds.
6. **No inline programs on command lines:** launch everything by file path or descriptor, so Windows limits never surface as intermittent refusals.
7. **Capacity-aware background reaping:** the warden and the agent harness should coordinate. Granted work must not be reaped by a second memory guard outside `repo`.
8. **Behavioural tests over source greps, and `@level-quick` smoke cases per feature** (from the morning report).
