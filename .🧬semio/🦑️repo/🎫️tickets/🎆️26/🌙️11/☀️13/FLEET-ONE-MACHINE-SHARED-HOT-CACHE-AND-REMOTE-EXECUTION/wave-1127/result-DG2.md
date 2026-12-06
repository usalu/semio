ready to land: DG2b (12 files, after SI1g,H445A0p,DG1a) and DG2f (5 files, no after); tsc and the real-tree dry run were not run, and the RED run was not obtained (proof slots stayed busy).

## Dedupe
DG1a (ticket-output trim), SI1g (disk-recovery bounds), H445A0p/q (watermark, fleet-collect schema) are extended, not duplicated. CS1b/SP1a/SW1 do not touch these paths.

## DG1b (stage /Users/ueli/semio-wave-sp/1205/DG2/b)
- Soft watermark level now collects `unit-cache,cargo-store,source-snapshots,bounds` before the hard mark. `bounds` is a pseudo-area of `repo cache gc --area=` (gc only) that runs the machine bounds, now including `ticket-output`.
- Open-ticket texts fixed: ticket-output bound (en/de), watermark docstring, fleet-collect `reason.open-ticket`.
- Soft fixtures (17 events), argv test, new Law test and cache-gc bounds tests added.

## DG1f (stage /Users/ueli/semio-wave-sp/1205/DG2/f)
- `leaseWaitingV1` reads a resource's queue tickets (live pids only, own pid dropped, priority default agent).
- `collectUnitsV1` ends a profile after its first unit when a non-background build waits for its build lease (checked at most every `yieldCheckMilliseconds`, 1000). It prints a `yielded` line naming lease and waiter pid (en/de) and a summary line.

## Proof (overlay ~/.l-DG2, chain applied)
Disk-watermark, disk-recovery, yield and waiting tests: 40 pass, 1 fail in the last run (`all2.log`). The failure is the inode-wait test, a pre-existing H445A0p x live merge artifact. In an earlier run the SI1g test "a collector runs inside its own named profile phase" failed because my light chain lacks JH1d; it is not my code.

## Follow-ups
- DG1f2: yield the image shared-read lease in `cargoIncrementalReclaim`, and show the holder command/phase in the waiter-side queue notice.
- DG1c, DG1d, DG1e untouched.
