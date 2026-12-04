ready to land: /Users/ueli/semio-wave-sp/1203/FR1/stage

# FR1: fleet readiness diagnosable (wave 1203/12, theme 6)

Queued as `FR1 ... W1b,K1,U1c,U3` (after W1b; K1 sits at the queue head behind U1c). Stage: 20 files, 9 modified, 11 new. fleet-status schema was re-based onto the live file once (another landing added `segmentReadBlockBytes`); stage.json regenerated.

## What was built
- Bounded attempts record `ready-attempts.json` (schema-first: `sidecar/ready/attempts/schema`), keyed by worker (origin), stage, attempt and toolchain input (stage digest). Entry: stable cause code (tool-setup-failed/timeout/memory/unknown, inode-limit, space-limit, warden-hold, unclassified), failing tool or prerequisite, sanitized excerpt (secrets stripped, 6 lines x 240 chars), next retry time, first attempt of the failure, repeats. Same failure on the same input keeps the first attempt and counts repeats; another input or cause restarts. Bounded by 16 keys, 8 attempts, 64 KiB. Written locally and mirrored to the fleet store; also on the disk-refusal path; cleared on stage success.
- `repo fleet status <worker>` shows the record (also in the workers summary as a blocker); bilingual en/de.
- Typed graph-warden hold: pool `warden-held` decision now travels in a closed `hold` field of the plan `Progress` frame; the plan client writes an owner-bound hold file next to the slice-report slot; the stage watch consumes it (`typedHoldLive`). A hold is not a stall (bounded: fresh 120 s, max 3 h, owner/pid/phase bound), a real wedge still times out (tests: held, none, released, overlong).
- Inodes and tool-setup memory next to disk bytes in the attempt resources.
- Setup stage reuse: completed stages keep their digest key; a wiring test asserts earlier stages are not re-run after a tools failure.
- Fixture: one setup tool failing repeatedly (tectonic memory line, same tool each attempt).

## Evidence (overlay, nice 10)
- Attempts: 9 unit (hand fixture + TS + independent Python oracle), 6 wiring (real runReadyV1), typed-hold real stage watch; fleet-status diagnosis 4; slice-report hold 3; resident hold-frame 5 (real service to client to slot). 23 of the last-run set pass; all earlier suites passed.
- tsc on the touched files: no errors in FR1 files (remaining errors are in live headroom, schedule/source, plan, unrelated).
- Pre-existing, unrelated: `tests/stage-completion` line 160 fails on the live tree too.

## Not done
- Per-tool reuse inside the tools stage and a tectonic verify that skips the print operation belong to the print owner (W2).
- The exact wording of the real 4096 MB / 2087 MB memory line is unverified against a live failure.
- Help/catalog entry for the `[<worker>]` synopsis not added (other 1203 stages touch catalog.json); CLI dispatch of the positional is covered by command parsing only.

## Current per-worker blockers (`repo fleet status`, read-only)
Summary: 0 ready, 13 working, 1 silent, 1 offline, 1 without a record.
- g1-m01..m03, m06..m08, m10, m12..m16: retrying the workspace stage (attempts 4 to 34, 1 to 12 failures in 12 h); warden guard and swap pressure on several (m02 and m10 swap about 25 GB, m06 danger).
- Duplicate host names on m03, m06, m15, m16: fix with `repo fleet hostname apply`.
- g1-m03 holds 102 GiB of ticket output.
- g1-m04 (Linux): offline 23 min, attempt 50: needs 100000 inodes free in /home/deck/semio/.cache, 0 free.
- g1-m05 (Windows): tools stage attempt 195, 12 failed and 2 stalled in 12 h; replica lagging 3539 files; 20.6 GiB free, collection refused; foreign workload about 39 GB under wininit.
- g1-m09: no record, daemon never ran.
- g1-m11: stale readiness beat (5.1 h), attempt 65.
- g1-m14: was off or asleep, shows working again.
