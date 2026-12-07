# RS86 result (12/06): capacity-units and owned-execution live failures

Stages RS86a (`1206/RS86/a`, after H445A0q,H447i,JH2a8) and RS86b (`1206/RS86/b`, after RS86a,H447i): queued, precheck OK.

## Capacity units (host-capacity)
- "the grown row is followed": stale expectation. The Grant schema requires `startMs`; the test row lacked it, so the row was rejected and the carried plan held. Fix: row carries `startMs:1` (RS86a). (A peer/land applied the same one-token edit to live meanwhile; the stage is a no-op then, base is the tip.)
- Python-model grid, real cause is slow code, not the timeout: `planCompileUnitsV1` called `validateJsonSchemaSubset` three times per plan, which snapshots and recompiles the whole schema each call (0.33 ms per plan; 45,760 rows = 15 s). Fix: compile each definition once and cache it (RS86a, units `🟦️.ts`): 15 s -> 0.3 s for the grid. The test is also split by pressure and host size (8 tests of 5-6k rows) so each Python call stays far below the 5 s default under load.
- Chain-only: "a build fits its reservation" took over 5 s on the chain because the Python oracle scanned 4095 counts per case with a growing slice sum (6-8 s under load 70). Fix RS86b: prefix sums, closed form after the peak classes; checked equal to the old function for 0..12000 MB step 7, big values, and an empty class list.
- Evidence (clone overlay of live + proof stage RS86b, default 5 s timeouts, proof-slot, load 65-75): units 23/23 twice; before: live 3 fail on the default timeout, chain 1-2 fail.

## Owned-execution
- UTF-8 report test: stale closure guard. The bundle now reaches `event-wait` (leaf, no imports; imported by leases/windows and the gate) and, on the chain via HR2b2j, the build `policy.json` through `decision/🏠️host` -> `♻️generation`. RS86a adds exactly those three paths to the neutral allow-list of the test (exact files, not the products folder). Not changed: HR2b2j's static policy import, because the generation host tracks the policy file as part of its closure on purpose. Reviewers of HR2b2j: the owned runner now depends on the product policy only through the host-capacity gate.
- Descendant-group drain test (152 s): NOT reproducible. On live it takes 9-14 s (3 rows x 2 implementations, 5 s timeout rows, 8 s settle), 17 s with 8 copies in parallel at load 60, and passes on the chain overlay (7/7 in 45 s). The 60 s budget is hit only when `ps` spawns stall (the `alive` poll runs `ps` per live pid under load 70+) or the machine is swapping; the earlier 152 s run was most likely such a stall, and no code change was made. Residual risk stays open.
- Evidence: owned-execution 7/7 on the chain overlay.

## Method hazards
- First overlay was built with `cpio -l` (hard links). It was reported and deleted by the coordinator; no linked file was written in place (new bytes were written after `rm`/by rename). Second overlay (`RS86-cl`) is `cp -cR` clones only, with the repo product modules cloned for the bunfig preloads.
- `repo test-file` failed on live ("Bounded physical Source revision required"), so proofs are plain `bun test` via proof-slot.
- Observed once: the live-host test hung 600 s on the first overlay while cpio ran heavy IO; not reproduced in 6 later runs.
