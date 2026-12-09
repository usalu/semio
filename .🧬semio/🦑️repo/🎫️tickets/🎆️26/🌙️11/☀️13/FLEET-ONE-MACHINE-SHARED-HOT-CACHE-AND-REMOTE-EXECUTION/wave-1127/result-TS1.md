ready to land: /Users/ueli/semio-wave-sp/1207/TS1/a (TS1a, precheck OK, dep TY1i; queued right after TG5, TG6, TY1i)


## Follow-up 12/08: restage on live's learned sizing (supersedes the design below)
Live now sizes the gate with `sizeGateRequestV1` (learned ratio of one class `gate-typecheck`, quantile and margin from `policy.estimates`, learned from completed runs). That already covers "learn from earlier runs with a declared quantile/margin", so the typecheck `capacity` rules, `typecheckBookingV1`, the schema/policy keys and the booking oracle of the first TS1a were DROPPED as duplicates. What live does not cover stays in TS1a (9 -> 8 files, no schema/policy edit, no dep on PS1a/CM4k):
- the held grant of the caller (`repo capacity run --memory=1024` of the land) still wins: a smaller one is now left and the tree gets its own grant under it (parentGrant), a sufficient one is reused;
- one class for all closures learns small runs and undersizes big ones: lineage `gate-typecheck` > `:<project>` > `:<project>:r<2^k files>` (`sizing.lineage`), the local compile passes the closure;
- a tree the warden ended above its grant (`overdue`, `danger`, `limit`; `HOST_OUTGROWN_REASONS_V1`) teaches what it held; completed trees teach their peak; pressured or failed ones nothing.
Dropped on purpose: the schema key for the reasons (CM4k edits the same host schema and would conflict; the list is a documented constant next to `hostOutgrownPeakV1`).

### TY1i restaged (in place, backup in the scratchpad)
- capacity: bases = TG5's tree; `megabytes?:number` (the closure forecast) overrides `fixedMegabytes` of the learned sizing request, without forecast the learned size applies; its test adds the forecast case (temp directory, so the learned store never leaks in). Proof: capacity test 4/4.
- Re-merged (3-way on the chain state before TY1i): typecheck/🟦️.ts, command/🟦️.ts, operations catalog.json, help fixture (live's `--strict` without `check`, TY1i's `--root=typecheck:` sentence kept in en and de). Precheck TY1i OK.

### PS1a
Merged its own drift (help fixture, typecheck/🟦️.ts, stage-run texts; backup in the scratchpad). Its remaining `chain-conflict` (operations@SA1j, help@A1n, remote@CB1c) comes from those predecessors, which are themselves conflicted (CB1c: client@FO1e, remote@H445A0q; SA1j: operations@RP1c; A1n: gate@G1o): restage them first, then PS1a. TS1a no longer depends on PS1a.

### Proof of the new TS1a
- Oracle `🛂️capacity/🧪️tests/🐍️.py` (json/math): `ok buckets 7 lineages 2`.
- Green: proof stage on live (capacity files in the TY1i state): capacity test 8 pass 0 fail ("stage test passed in 1250 s"); taught-command overdue/limit rows from the warden log pass in the earlier run.
- Red: not rerun for the new tests (the overlay build costs ~20 min); the tests import `typecheckLineageV1`/`typecheckClosureBucketV1`, which live lacks. The first design's red run (a0) stands for the outgrown rows.
- The full simulated landing state (stage `--proof-stage`) fails to load for an unrelated reason: duplicate exports (`evaluateHostCapacityV1`, `decideHostCapacityV1`, ...) among queued host-capacity stages.


# TS1 (first design, partly superseded): the type check books the peak its compiler really held

## Evidence (warden log of 2026-12-07)
Three tsc kills of the land gate: 3243 MB vs grant 1024 (danger), 3776 MB vs 1024 (danger), 3387 MB vs 2560 (suspended too long, reason `overdue`). The real peaks are 3.2-3.8 GB; grants were 1-2.5 GB.

## Root causes
1. The compiler wrapper (`withTypecheckCompilerCapacityV1`) asked a fixed `kinds.check.megabytes` (4096) and, when a grant was held by the caller (`repo capacity run --memory=1024`, the land process), it silently inherited that smaller grant: the request was never admitted. So the 4096 never applied in the land gate.
2. No class existed for the compiler: nothing recorded the tree peak, so nothing could be learned.
3. `hostOutgrownPeakV1` taught only `danger` cancels; the `overdue` kill (suspended too long, 827 MB above grant) taught nothing.

## Fix
- Schema first: typecheck policy `compiler.capacity {quantileBasisPoints 9500, marginBasisPoints 1500, minimumSamples 2}`; host-capacity schema `Protocol.outgrownReasons [danger, overdue, limit]`.
- `typecheckBookingV1`: quantile+margin of the absolute peaks of the most specific measured class (lineage `typecheck`, `typecheck:<project>`, `typecheck:<project>:r<2^k files>`; one outlier left out; leaf-first borrowing), never below the declared/forecast size, never above the machine share.
- Wrapper: a held grant that covers the booking is reused; a smaller one is left (parentGrant set) and the tree gets its own grant sized to the booking; the tree peak of completed runs, and the megabytes the warden saw above the grant at a cancel (`overdue`, `danger`, `limit`), teach the class (pressured, failed runs teach nothing).
- Rebased on TY1i (forecast `megabytes` param, priority) and PS1a: the forecast is the floor, the learned class raises it.

## Proof
- Red: stage 1207/TS1/a0 (tests only): capacity test "Export named typecheckBookingV1 not found", taught-command fails.
- Oracle: `🛂️capacity/🧪️tests/🐍️.py` (json/math only): `ok booking 9 buckets 7 lineages 2`; incident peaks 3243/3776/3387 book 4342 MB (before: 1024/2560).
- Green on live (stage a before rebase): host-capacity 31 and capacity 10/8 tests pass; proof stage `p` on live: same pass. Remaining failures of the typecheck suite file are pre-existing (declaration drift scanner x2, verified failing on HEAD without my change).
- Typecheck: no error in changed files; 2 errors in remote-execution lease file are a peer's.
- Not run: the rebased `a` itself as stage (needs TY1i/PS1a landed); live code untouched.
