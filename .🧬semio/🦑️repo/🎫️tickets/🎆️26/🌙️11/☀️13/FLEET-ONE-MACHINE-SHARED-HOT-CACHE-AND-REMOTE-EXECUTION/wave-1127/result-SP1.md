ready to land: SP1a (/Users/ueli/semio-wave-sp/1205/SP1/a, 16 files, after FS2a,FS2c; queued, precheck result at the end of this file). It lands only after FS2c, which is currently held (HOLD-RS57).

# SP1 (12/05): the store's cap and the stage cargo admission read one declared reservation

## 1. Where the 16 GiB lives
- Module: `🌡️host-capacity/💽️disk/🟦️.ts`, `admitBuildDiskV1` -> `recoverBuildDiskV1` -> `judgeDiskV1` (`🌡️host-capacity/🧹️disk-recovery/🟦️.ts`): a heavy command must find `need + reserve` free, where `need` = `expectedDiskGrowthBytesV1` (a hard-coded 4 GiB for `cargo`) and `reserve` = `CAS_BUDGET_V1.largestNeedBytes x safetyFactor` = 6 GiB x 2 = 12 GiB. 4 + 12 = 16 GiB; below it a collection runs first (below 4 + 1.5 GiB it waits and refuses). `repo stage cargo` reaches it through `repo cargo` (capacity gate, `host-capacity/🟦️.ts` line 401).
- Disk: `measure(root)` = the volume that holds the CAS root (`~/.cache/semio/cas`, disk48s1, 83 GiB). It is not the scratch of the stage: the overlay (`~/.l/3f08/st-*`) and the workspace are on `/System/Volumes/Data` (131 GiB free). The CAS volume is judged because the cargo ingress writes the unit cache (object writes, 4 GiB declared) into the store on that volume, and the budget is derived from the store's partition.
- Contradiction: the store side kept `reserve(role)` free (cache-host on 83 GiB: 9.96 GiB; FS2a: `floor((total - reserve - tenants) x highWatermark)`), the admission side asked 16 GiB. A store at its cap could never leave what the admission asked for (FS2a left 16.15 GiB at the cap with 12.1 GiB of tenants, a margin of 0.15 GiB that any overlay growth removes). Two reserves, one hard-coded need, no link.

## 2. The model (one declared tenant reservation, no flag, no second policy)
- Schema (`🗄️cas/🧬️schema/🔣️.json`, `sizing.commandNeeds`): `[{operation:"cargo", bytes:4 GiB}]`. The declaration moved out of the admission code. `expectedDiskGrowthBytesV1` now reads it (`casCommandNeedBytesV1`); `SEMIO_BUILD_EXPECTED_DISK_BYTES` stays the operator's override.
- `casStandingReserveBytesV1` (`🗄️cas/🌡️partition/🟦️.ts`): the free bytes the store leaves = the larger of the role's hard reserve and, on a volume that derives its disk budget, `largest declared need + budget reserve` (exactly the `judgeDiskV1` target), at most half the volume. `casVolumeCapBytesV1` subtracts it instead of the bare role reserve, so the store collects ahead of time. The hard reserve (`casReserveBytesV1`: refusal, status text) is unchanged.
- Why this half of the two options: the admission is the code that already existed with a typed need and a derived budget; the cap already had the tenants term. Only the number they share was missing. The admission code path (`judgeDiskV1`, recovery, writers) is not touched.
- Rust status projection (`🗄️cas/📋️status/🦀️.rs`) has the same formula (`standing_reserve`), parity through the shared fixture.

## 3. Before and after (cache host, 83 GiB volume, 12.1 GiB of tenants, role cache-host)
| | cap in force | free when the store is at its cap | admission target | margin |
|---|---|---|---|---|
| before FS2a | 60 GiB | 10.9 GiB | 16 GiB | -5.1 GiB: every stage cargo stalls |
| FS2a | 54.75 GiB | 16.15 GiB | 16 GiB | +0.15 GiB: stalls as soon as a tenant grows by 0.2 GiB |
| SP1 | 49.25 GiB | 21.65 GiB | 16 GiB | +5.65 GiB: collection starts at 44.3 GiB of store (free 26.6 GiB) |
- Stage cargo admitted: before, at free >= 16 GiB, which the store's own cap never left (free sat at about 10 GiB, the reserve). After, at free >= 16 GiB still (the admission is unchanged), and the store's cap now guarantees `free >= standing reserve` at its cap for every volume, role and tenant size (the invariant is tested over the 231 frozen rows: a store at its cap is "allow" for the cargo need).
- Live now (df of the cas volume at 11:xx): 15.4 GiB free; once FS2a+SP1 land and the store collects to 49.25 GiB the free room rises above 21 GiB and stays there while tenants stay near 12 GiB.

## 4. Tests (TDD, independent oracle, language-agnostic vectors)
- Red first: the new volume-cap rows (117 of 231 frozen `[cap, tenants]` rows changed, 57 of 1282 capacity rows, 7 of 217 full-cause rows) were produced by the Python oracles (`🧱️volume-cap/🐍️.py`, `🐍️capacity.py`, `🈵️full-cause/🐍️.py`), independent of the TypeScript; the TypeScript failed them until the partition change.
- New tests in `🧱️volume-cap/🟦️.ts`: the standing reserve is the declared reservation (16 GiB on 83 GiB cache-host, the role reserve on 926 GiB and on a non-derivable volume; the admission reads the same declaration); a store at its cap leaves exactly what `judgeDiskV1` asks for (allow for every derivable row with a cap above the minimum, 15.8 GiB free -> collect-background, 21.65 GiB -> allow).
- New shared status case `volume-store` (fixture + expected json/text): TS and Rust agree (cap 48,318,382,080 = the Python oracle).
- Existing frozen values moved, not dropped: owned-volume (sizing carries `commandNeeds`; the "store below its cap" case uses a 50 GiB store and a 100 GiB host so that its premise (tenants) holds), 83 GiB case 54.75 -> 49.25 GiB.

## 5. Proof (chain overlay `~/.l/3f08/st-SP1-a43adc`, `repo stage chain` from the idle ST1 boot overlay `boot-RS55`; nice 15, transpiler cache off, direct bun `--timeout 120000`, pinned python 3.14.4)
- Chain: H440i, N7g, CL1b, S2b, FS1b, F1a2, TC1k, FS1, FS2a, FS2b (at that time the queued FS2b; now FS2c with identical files for my paths), SP1a: 401 files differ from live, 12 merged three-way, **1 forced**: FS2b's `🌐️remote-execution/🗄️content/🟦️.ts` conflicts with the earlier stages (the chain refused there without `--keep-going`; not my file; FS2c is the restage of it).
- Bun, my touched test files: volume-cap 6/6, owned-volume + full-cause + volume-cap 16/16, cas tests, disk admission tests, blob-bound, status contract: pass. Wider sweep (cas, disk-recovery, disk, disk-watermark: 40 files, 370 tests): 359 pass, 10 fail; none is in my files: 4 fail identically on live (image-slack reclaim x2, staging collector, watermark stale lock), 1 is the forced FS2b content client test, 1 is `host disk recovery reclaims quiet same-volume snapshots` which passes on live and fails in the chain overlay (it does not touch my files; chain-overlay effect, cause not isolated). The remote-cache directory run hung in `graph-class` (known baseline).
- Rust: `cargo test -p semio-framework-repo-cas-status` (pinned nightly-2026-07-20, `CARGO_BUILD_RUSTC` set, empty wrapper, nice 15) in the overlay: 3/3 pass including `shared_status_cases` with the new `volume-store` case. The workspace's cargo config writes unit outputs to the shared build dir, the private `CARGO_TARGET_DIR` stayed empty.
- tsc over the 6 TS files of the stage (overlay tsconfig with `files`): 0 errors in them; 4 errors, all in the forced FS2b content file (`complete` / 3-vs-4 arguments).
- `repo stage typecheck` through the RS55 boot overlay could not run: the compiler runner there fails to import `./🛂️capacity/🟦️.ts` (stale boot overlay, not mine); the direct tsc above replaces it.

## 6. Not done / for the coordinator
- SP1a is chained behind FS2c, which carries `HOLD-RS57`; it is not runnable until RS57 releases FS2c. If FS2a lands alone, SP1a still waits (its bases for schema, full-cause oracle are FS2c's tree).
- The status text still prints the role's hard reserve, not the standing reserve (the hard reserve is the refusal bound; the standing reserve is the collection bound). A line for it would be new wording in en/de; left out.
- Observed cost: a cold `repo stage chain` took 1804 s plus a second 40-minute refresh for the typecheck under load 85-95.
- Cleanup: overlay `~/.l/3f08/st-SP1-a43adc` and `st-SP1-*` locks, `boot-SP1` partial clone (deleted), logs under the ticket `🗑️generated/SP1` are removed at the end.

Precheck (12/05): `SP1a OK` (GT1b chain-conflict at BS1b is not this stage).
