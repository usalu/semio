# Energy fleet status

Usage window resets 2026-12-24 09:00 UTC. At 03:23 UTC: 0 % used.

| Time (UTC) | Event |
| --- | --- |
| 03:23 | Read today's reports: eight workstreams of code, none compiled. Ticket was still open and is reused. |
| 03:24 | Started energy-engine, energy-editor, energy-browser (Sonnet 5.6), rules in `fleet-coordination.md`. |
| 03:26 | Engine check with 5 jobs asked for 6 GB and never started. Stopped it; energy-engine restarts it with 2 jobs. |
| 03:26 | Stopped the semio MCP services of the four energy sessions (1 GB reserved each). Reported as g1-m15-399. Asked the BIM coordinator about theirs. |
| 03:27 | `repo fleet why-not-ready`: "The fleet store could not be read." Fleet not usable, builds stay on this Mac. |
| 03:27 | BIM stopped its semio MCP services (+557 MB headroom by its report). Component order agreed: BIM 1223d, 1223e, then energy, or swapped on request. |
| 03:32 | energy-engine's workspace check (2 jobs) queued. An earlier entry here said it was running; it was only queued. |
| 03:31 | `ux-gap-audit.md` finished; ranked into waves A and B in `fleet-coordination.md`. |
| 03:34 | Engine and editor checks still queued behind a BIM benchmark (1785 MB) that does not fit beside BIM's component build. Asked BIM to requeue it. Sessions use the wait for tests without Rust, reviews and design. |
| 03:35 | BIM: Claude's processes cannot reach LAN machines. Confirmed here (errno 65 in 0 ms for two LAN hosts, router reachable). Fleet and remote cache need the macOS Local Network permission for Claude: **user action**. No workaround through launchd or ssh. |
| 03:35 | BIM skips 1223d and builds 1223e directly, several hours by its estimate, cold cache. Asked for one component slot once our crate compiles. |
| 03:36 | The engine check itself asked for 6010 MB (`--workspace`, also with 2 jobs). Told energy-engine to use batches of 4 to 6 named crates. |
| 03:36 | energy-editor found shared editor files set back to HEAD at 14:43 local (g1-m15-402) and restored them from transcripts. Confirmed: HEAD holds none of today's energy work. Engine and framework markers are present. Cause: replication; another machine's newer write replaced local versions, see `overwritten-files.md`. |
| 03:38 | `.cache/energy-goal/guard.py` saves every changed energy file each minute and reports files that turn back to HEAD. |
| 03:38 | Ended a `git log -SDrawZone --all` of energy-editor (1.1 GB, 11 min) that kept builds waiting. |
| 03:43 | Guard alarms so far were deliberate edits of energy-editor (folder case rename, removed session dependency), not reverts. |
| 03:44 | Both energy checks still queued (12 and 8 min), about 2.3 GB short beside BIM's component build. Energy sessions hold all other repo commands; asked BIM to hold theirs until the two checks start. |
| 03:45 | All overwritten energy versions found in `.cache/f/lost` (sidecar files name the paths; BIM found the folder). Copies in `.cache/energy-goal/lost`, diffs to the live files in its `diff`. Restoration from transcripts was mostly complete; nine files go to energy-editor for a line check. The export report was overwritten as late as 19:09 local. |
| 03:46 | Wave A is written ahead in unmounted files by all three sessions. |
| 03:47 | BIM stopped its 1223d build and three commands to make room; ended our second history search. Checks still 2.5 GB short. |
| 03:49 | Measured: replica daemon 2.7 GB (reported), BIM's test Chrome with runner about 2.5 GB (asked BIM to close it between runs). |
| 03:51 | Lost versions merged by energy-editor. It had also edited BIM's energy export file; reported to BIM, not to be repeated. |
| 03:52 | Python checks: 310 mutation kinds, 1241 handlers, 0 failed; 1240 snapshots and 620 diffs match the (unchanged, closed) reference schemas. |
| 03:56 | BIM closed its test browser. Ended two test-file runs of energy-editor (2 GB reserved each). **First engine batch compiles.** |
| 03:57 | Editor leaf check ended with 101 before compiling: stale Cargo.lock. Being refreshed. |
| 03:59 | Wave A written unmounted (rows 1, 3, 5, 6, 7, 8, 10, 14, 16); wave B started. Mount order: 14 before 8, 1 before 16. |
| 04:00 | Engine library batch 0 compiled without errors: units, props, calendar, error, air-exchange (107 units, 3 min 52 s compile time). |
| 04:07 | Wave B written unmounted: 2, 9, 11, 13, design for 4 and HVAC inputs; 12 without UI; 15 in work. |
| 04:08 | By reading: a run cannot read a linked EPW that is not open (`link-read.target-unavailable`; native `not_wired`). Framework fix assigned to energy-editor, acceptance case to energy-browser. |
| 04:08 | Engine library batch 5 compiled without errors; 10 of 56 engine crates. |
| 04:09 | BIM estimates 1223e done between 22:00 and 23:30 local. Its offer of a slot before 21:00 declined, our plugin crate will not be ready. Ours starts after BIM's link. |
| 04:11 | Closed linked EPW: full fix needs a persisted local head, a read-only hub admission and a native materializer, so it is a **known gap** for this release (`link-read-closed.md`, blocker g1-m15-411). Tonight: the imported file stays open as a visible tab, and one click opens it when it is closed. |
| 04:11 | All wave rows are written except 12 (no UI) and 4 (design). energy-browser orders the mounts in `mount-plan.md`. |
| 04:16 | Correction, by reading: read leases exist only on the hub path, so an EPW imported on this device cannot be read even while open. The open-tab solution alone does not work. Local read lease assigned to energy-editor (proof by test first); hub and native stay a known gap. |
| 04:19 | `mount-plan.md` ready (14 steps). Row 12 needs no framework change; its interface is being written. Sizing and setpoint display assigned to energy-editor. |
| 04:21 | Local linked EPW read proved impossible today (`link-read-local/proof.ts`), too large for tonight. New route: imported weather is stored in the energy model, part of the one schema change; size limits are checked first. |
| 04:23 | Editor leaf check green: 5 of 96 artifact crates (diff-splice, native-derive, diff-patch, snapshot-sqlite-admission, snapshot-bridge) with tests, exit 0. Next: all artifact crates on green engine crates. |
| 04:23 | Document size limit of 256 KiB is under investigation (`document-size-limit.md`): large models may not reopen. |
| 04:27 | Engine batch 10 got capacity after 19 min and ended with 101: replication had replaced both energy Cargo.lock files with old ones from g1-server at 20:15:55 local. Restored from the guard's copies; the guard now reads the conflict log too. |
| 04:29 | All new `repo cargo` runs refused: stale-binary-contract (tool registry of 20:17 newer than the installed repo). The automatic reinstall gives up without queueing; energy-main runs `repo run repo-mcp:install` queued. |
| 04:45 | `document-size-limit.md` (reading and calculation, no run): the energy document may hold 8 MiB, the 256 KiB limit is for members. 5-storey office: about 29,000 zones without history; 500 zones: 16k to 41k single edits, but only 8 to 18 moves of the whole building. Decisions: weather goes into the parent document; a compact move mutation and a size warning are written. |
| 04:52 | repo install failed: `stage quickcheck` and `fleet agents` had no row in the MCP build surface. Declared the first as a tool, listed the second as excluded (its author decides), g1-m15-416. Second attempt since 04:54. |
| 04:56 | Edit limit, by reading and calculation: 8,192 operation ids per document, unguarded; 500 zones allow 2 drags of all zones or 16 multi-edits, and a saved document may not open. BIM's coordinator owns the framework fix (bim-perf). Energy writes compact mutations; a proof test is in work. |
| 04:58 | HVAC inputs (hot water, plant, air loops) postponed: 14 of 17 mutations need derive support that does not exist; handed over in `hvac-inputs.md`. Compact move needs a compiler; energy-browser writes it later. |
| 05:00 | Second repo install failed: compact forms of the operations catalogue not regenerated after 20:48. Regenerated, 5 tests pass. Both installs had pruned three checkout snapshots (f2b82607ee75, 5d1a44cc7889, edf34fdc9324), one had been the source of BIM's 1223d; reported to BIM. |
| 05:02 | Third install runs with all existing snapshots held (`hold-snapshots.ts`). weather-states.json, replaced by g1-m16 at 21:00 local, restored. |
| 05:03 | repo cargo works again: the tool registry was changed back at 20:31 local, so the installs after that were unnecessary (energy-main noticed at 21:03). g1-m15-421. |
| 05:08 | BIM ended the fleet's `run-many` for norm-din4108, which had asked for 12 graph plans in 56 min and finished none. |
| 05:17 | g1-server replaced four energy lock files with old versions; restored, the guard now restores provably old versions by itself. |
| 05:25 | BIM's 1223e stopped on the limit of 4,000 active lines per crate; energy-browser checks our crates. |
| 05:42 | Engine: num, envelope, fenestration, precompute, scene green (--lib). |
| 05:57 | `crate-limits.md`: em-editor-edit and em-mut-window-layer over the limits now, em-mut-model after the weather step; energy-editor splits. The xlsx crates have approved limits; an earlier decision to drop the xlsx export was wrong and withdrawn before it was applied. |
| 06:03 | First check of 79 artifact crates stopped in semio-os-spr: replication files arrived half written, origin not proven. Restarted. |
| 06:26 | Both energy runs ended for BIM's component link, no-cargo set. State: 22 engine crates started without an error, results and ledger included, not finished; artifact check at 449 units, no artifact crate reached. |

## Verified so far

The Python and schema checks above, 15 of the engine's 56 library crates and 5 of the 96 artifact crates compile. 40 TypeScript tests pass under bun (open-with, gestures, doors, monthly, results twin, chart readout) and both publication checks. No Rust test and no browser run of the energy plugin has finished.
