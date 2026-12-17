# Coordinator State

A successor session should resume from this file. Updated 2026-12-15 06:20 PST.

## Goal

Build `@semio-tech/semio-tech-play:build` (release) on this worker and return the build. Every fix must work for the whole fleet.

## Hard Rule Until Steps 1–5 Land

Run no heavy I/O on this host: no release build and no parallel test runs. The host wedges behind userspace disk images ([root cause](worker-wedge-root-cause-2026-12-15.md)). The release LaunchAgent `tech.semio.worker.play-release` has `RunAtLoad=false`.

## Work Streams

| Stream | Doc | State |
|---|---|---|
| Memory gate over-grant and growth stall | [graph-growth-overgrant.md](graph-growth-overgrant.md) | Code is in source (TS and Rust `settleGraphPlanDecisionV1`, slice-pool `plan-grant-unfundable`). Tests have not run |
| Storage steps 1, 2, 6, 7 (directory backend, fold-safe, CAS, budget) | storage-directory-backend.md | Agent running |
| Storage steps 3, 4 (lanes on `~/.l`, delete overlay volume and hot-volume) | snapshot-lanes-on-worktree-volume.md | Agent running |
| Storage step 5 (delete the image stack, deny-list law) | [design](storage-without-disk-images-design.md) | After steps 1–4 |
| Root liveness watchdog in provisioning | worker-liveness-watchdog.md | Agent running. Needs one `sudo` provisioning run per worker |
| Stale-snapshot test verdicts: test-file silently ran a 2026-12-14 09:59 snapshot when a peer half-edit blocked promotion, so every pass is suspect | stale-snapshot-verdicts.md | Agent running. The blocking peer edit (unexported port delegators in `🧾️custody/🟦️.ts`) was fixed by the coordinator on 12-15 06:40 |
| Concurrent test admission. Four agents testing at once drove compressed memory to the Warden danger ceiling. The Warden killed live-tree promotions, so tests fell back to a snapshot 21 h old | — | Interim: every agent tests through the host-wide lock `scratchpad/serial-test.sh`. Long-term: the host-capacity gate should admit test runs against compressor and swap headroom, not just free memory, so concurrency is safe without an external lock |
| `hdiutil`/`diskutil` probe storm | — | Largely superseded by step 5. Re-check after it |

## Then

1. Run the switchover on this worker, following the design.
2. Run the affected tests serially.
3. `release-job.py arm-retry` on the last attempt, then `launchctl kickstart gui/$UID/tech.semio.worker.play-release`.
4. Monitor the attempt log and fix source-churn failures.
5. `release-export` gives the build in `dist/cdn`.
6. Close the ticket.
