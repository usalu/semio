NOT READY: SP/H197/stage-H180 (rebased, never run: no idle worker accepted any proof file in 45 minutes)

Stage: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H197/stage-H180 (62 files, 39 with bases, 23 new; supersedes SP/H193/stage-H180). Land order: SP/H122/stage-H122 rebased (with the three H193 resolutions in SP/H193/h122-resolutions, still valid), then SP/H175/stage, then this stage, all with `repo land --rebase`. Gate check pending (train).

# H197

## 1. Rebase (done, read and merged only)
- Rebuilt the baseline against live of 01:45: three-way merge of H122 and H175 over live (SP/H197/pre3; for H175's two bases that live changed since, catalog.json and the cache-gc command, I recovered the base content from SP/H165 and SP/H148). Conflicts: the same 3 as H193 (unit gc tests, sidecar ready, cache-gc command); the hunks are unchanged, H193's resolutions apply byte-for-byte (verified by a hunk-wise resolver: 0 residual diff, ready differs only in key order).
- Live drift since H193 (landings 00:00-01:03): unit-cache schema (stall watchdog text), unit-cache gc (temporariesBytes), operations catalog (h169r). Only gc/🟦️.ts is also in this stage: three-way merged cleanly. Every other stage file is identical to H193's. Nothing of the stage is provided by live or H175 (all 23 new files absent from live; H175 holds the doctor/retention files that H193 already merged in).
- Fixed: stage.json title was 417 characters (H172/s2 was refused for a title over 200): now 144.
- Scripts: T/🧰️scripts/H197/ (assemble.py, overlay.sh, run-files.sh, tc.sh, go-test.ts, hdiutil-test.ts, make-proof.py). Use `python3 -I` (select.py in that folder shadows the stdlib module).

## 2. Typecheck: NOT RUN
H192's guarded window (budget-table mutex, slot) ran at 01:47-01:56: every attempt answered local/no-idle-machine, no worker ran the typecheck. Table verified byte-identical and valid afterwards, mutex and slot released.

## 3. Test files: NOT RUN
63 test files + syntax test + Go test + hdiutil test, production remote port, parallelism 2, slot held 02:00-02:28: every attempt `no-idle-machine` or `queue-timeout`. Fleet at 02:05: 2 workers ready (m03, m10, memory level guard/danger), 13 working, all others refusing no-headroom (3-5 GB free, converging after the 01:03 landing). I stopped my own run (recorded pids, identity checked), slot and mutex released, proof folders and generated output deleted. Nothing of this stage has run on any machine since H193's s3 (28 files green earlier on the pre-rebase tree, see result-H193).

## 4. Go test: NOT RUN (prepared)
go-test.ts: copies the tickets module and its local replacement owners into a scratch world, lays the staged files over their live twins (the Go purge test reads its fixture relative to the module, so a plain overlay would test the old fixture), builds the canonical overlay with the production `canonicalGoPlan` and runs `go test -overlay -run 'Purge|LiveTicketWriters'`; expects the three named tests to PASS. Needs a worker with Go (~/.local/bin/go).

## 5. hdiutil measurement: only the read-only part (coordinator, stat/statvfs, not a worker)
Cache images of this checkout (.cache/b/<id>/fixed.dmg, format UDRW, sparse files), GiB:
| image | declared | allocated | used in volume | over 32 GiB |
|---|---|---|---|---|
| r (rust) | 40.0 | 18.8 | 9.3 | yes (8 GiB above the cap) |
| g (graph) | 32.0 | 31.4 | 30.9 | no, exactly at the cap and 95 % full (fleet finding image-full) |
| d | 27.2 | 10.1 | 10.1 | no |
| p | 24.0 | 3.1 | 2.4 | no |
| t | 8.0 | 3.8 | 3.8 | no |
| o / n / l | 2.0 / 1.5 / 0.1 | 0.5 / 0.6 / 0.0 | same | no |
Reading: a 32 GiB cap costs r nothing in data (9.3 GiB used, 3 shards of 32 GiB never needed); it matters for g, which is full at the cap: its next growth needs a second shard (H122 allocator already shards above the cap), so the cost is a split of g, not a loss. The 18.8 GiB that r holds against 9.3 GiB used is the part the cap exists to give back: DiskImages2 forwards trim only below 2^35 bytes (record 2026-11-23), so an image above 32 GiB keeps its freed blocks until it is retired and born again below the cap. Moving the used bytes of r costs about its 9.3 GiB of copy. NOT measured on a worker: the scratch experiment (raw read/write images of 32/33/40 GiB, 1 GiB fill and delete, product's sibling-volume kick, copy time) is in hdiutil-test.ts and never ran.

## Not covered
Everything executable of this stage (typecheck, 63 test files, Go, scratch hdiutil) is unproven after the rebase; H193's s3 results hold only for the pre-rebase tree. Real `hdiutil` on live images, real cargo test in a live lane, the doctor against a real checkout: never run.

## Retry
`cd checkout; zsh T/🧰️scripts/H197/overlay.sh s3` (needs SP/H197/merged), `cat G/s3.syn G/s3.go G/s3.hdiutil G/s3.full > G/s3.list`, `WAIT=40 zsh T/🧰️scripts/H197/run-files.sh s3 G/s3.list 2`, then `zsh T/🧰️scripts/H197/tc.sh G/tc2`, when `repo fleet status` shows workers ready with headroom. SP/H197 trees: merged, pre3, stage-H180, tcstage.

NOT READY: SP/H197/stage-H180 (after SP/H175/stage) - rebased onto live and H122+H175, but no worker had headroom to run the typecheck, the test files, the Go test or the hdiutil scratch test
