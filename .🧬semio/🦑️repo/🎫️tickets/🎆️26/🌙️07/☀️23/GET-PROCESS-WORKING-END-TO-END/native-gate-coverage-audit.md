# Native Gate Coverage Audit

Read-only comparison with `handoff-2026-12-01.md` and the live waiters; no builds or receipt changes. This is a structural audit, not a green verdict.

`acceptance.sh`'s Rust section selects bridge; metal, wood, robotic and concrete extension workspaces; catalog JSON oracle; typed-operation companion; Process3D workspace; three Process Hub packages; and Process plus Demonstrator descriptor freshness. The staged `native-workspace-sweep.py` separately covers declared Process3D library, doctest and 25 integration targets in 27 stages; no automatic invocation of this fallback was observed. It requires explicit use after an eligible interruption, and stage passes retain the previously noted feature-unification limitation.

At inspection PID 83593 was stopped. Its continuation runs the original Process3D workspace then `regen-descriptors.sh process demonstrator`; Hub retry PID 11788 waits for descriptor status, funded pages PID 57703 waits for Hub status, stall PID 69846 waits for pages status, census PID 68819 waits for stall status, and PID 88177 waits for census then runs LocalQuery and another Process3D workspace. These status gates test nonempty terminal files, not success. Each result must be checked separately; a failed stage does not block downstream and a parked coordinator cannot progress until deliberately resumed. The queued explicit descriptor arguments include both handoff stale descriptors; the descriptor helper's default list alone omits Process.

The observed queued chain does not rerun bridge, four extension workspaces or catalog JSON oracle. Handoff records older green bridge/metal/wood/robotic and Dec 2 notes record fresh bridge and concrete passes; verify actual receipts, coverage and source freshness, and ensure the catalog oracle is accounted for before accepting the whole Rust gate. The portable result-publication AJV/SQLite/Buffer suite is documented at three tests / 40 assertions; no new portable rerun was found in the queued native waiters. Inspect current source/fixture provenance before deciding whether that earlier receipt covers the final cut. Handoff also requires full browser and TS acceptance, three world chains, independent test-edit audit, and cleanup, which are outside this native gate comparison.

## Existing Native Receipts

Local times on Dec 2 unless stated. Omnibus `🗑️generated/acc-d1202native-status.txt` reports the individual terminal statuses; matching logs carry the test summaries. Standalone statuses are separate files.

| Scope | Terminal receipt | Observed result |
| --- | --- | --- |
| Bridge workspace | `d1202-native-bridge-recheck.status`, 03:20:58 | 0; three tests passed |
| Metal workspace | omnibus, 00:44:49 | 0; four plus one tests, zero doctests |
| Wood workspace | omnibus, 00:55:56 | 0; five plus one tests, zero doctests |
| Robotic workspace | omnibus, 01:12:21 | 0; four plus one tests, zero doctests |
| Concrete workspace | `d1202-native-concrete-recheck.status`, 03:35:19 | 0; four plus one tests, zero doctests |
| Catalog JSON oracle | omnibus, 01:17:52 | 0; zero unit and zero doctests; compile-only gate, extension tests exercise its assertions |
| Typed-operation companion | omnibus, 01:27:01 | 0; 25 passed, one filtered |
| Process descriptor | `acc-d1201fresh-native-status.txt`, Dec 1 21:39:13 | 0; one `descriptor_is_fresh` test passed; Dec 2 rerun terminated 143 |
| Demonstrator descriptor | `descriptors/verify-demonstrator.txt`, Dec 1 07:48:20 | one `descriptor_is_fresh` test passed after regeneration; Dec 2 rerun failed linking 101 |

Scoped file-mtime inspection found no direct `.rs`, `.json`, `.toml`, or `.semio` source edits after Dec 2 00:00 within bridge, each extension or catalog source directories, ignoring nested generated scheduler files. This is a cheap change indicator, not content identity or dependency provenance. Shared framework dependencies changed after these live-tree tests, and descriptors have documented later utility/manifest changes; the earlier receipts do not prove final-cut compilation or descriptor freshness. Explicit Process and Demonstrator regeneration/rechecks remain queued. Avoid declaring the entire current-source Rust gate green from these older receipts alone.
