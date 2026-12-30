# 🔍️ `repo limits --all` diagnosis

## 🧾️ Verdict

Exit 1 is a **legitimate finding**, not a tool failure. The run completed normally (`EXIT=1` in `🗑️generated/limits-all.txt`), the report is well-formed, and every reported row is a deliberate check of the policy. Wall time was 1 min 25 s (user 5.9 s, sys 27.2 s).

## 📊 Report header

- 203 over, 47 near (line share from 80 % of 4000, memory 80 % of 1536 MB, predicted units 80 %).
- 87,100 files, 5,603 manifests, 605 aggregates, 5,571 compile units looked at; 24 recorded peaks.
- Crate measurement is paged: page 1 of 28 (200 crates per page). Only page 1 was measured.
- Output is capped at `limits.maximumRows` = 200, so 3 over and all 47 near rows are **hidden**. The report says "truncated".

## 🔎 Shown findings (200 over, all typed findings)

| Group | Count | Where | Nature |
|---|---|---|---|
| `debug` print macros in library code (`eprintln!` 135, `println!` 9, `eprint!` 3) | 147 | 138 under `🧰️framework/🛍️products`, 48 under `✏️s/🔌️plugins` (overlap with the 138/48 split is by top two segments) | Real per policy. Mostly library code writing to host streams. |
| `mod X` mounted via `#[path]` to a missing file (`laws`, `graph_manifest`, `wires`, `registry`, `writer_languages`, `nakagin`, `funding`, `tests`, ...) | 53 | `✏️s/🔌️plugins` and `🧰️framework` | Mostly targets under `🤖️generated/`. That folder is gitignored (`.gitignore` line 98, `**/🤖️generated/`) and does not exist in this checkout. The limit check says these crates do not compile. |

Hidden (not shown, cap reached): 3 more over rows and 47 near rows. Their kinds are unknown. Lines, memory, predict, lock, and `Cargo.lock` findings may be among them. None of the shown rows is a lock finding, so the `Cargo.lock` check is not the cause of the exit code.

## ⚠️ Caveats

1. The `mod … #[path]` rows are a state of the checkout. Generated sources were not produced here. Run the generators before judging them as source defects.
2. The `debug` rows are real policy violations. Some plugin paths may be intentional host-stream use. The policy has an explicit `exemptPrefixes` list for that.
3. The 47 near and 3 hidden over rows need a narrower run to see.

## ⏱️ Where the 85 s goes (from code reading, not timed)

The run prints no per-phase timestamps, so this ranking is by code shape. Measure before acting.

1. **Native inventory of about 87k files.** A spawned native worker (`📁️inventory/📡️worker`) runs `captureOwnedCommandResultV1` to list `--all` roots. Then `admitted()` in `📁️inventory/🦀️.rs` calls `canonicalize()` and `symlink_metadata()` per path. This is the likely source of the 27 s sys time.
2. **Per-file read and scan.** `limitsFilesCheckV1` reads each file (up to 8 MB), counts lines, runs `debugProbesOfV1` and `deriveAggregatesV1`, and for `.rs` files does derive and probe work. This is sync TypeScript on the main thread.
3. **Module-path scan.** `🧭️module-paths/🟦️.ts` (lines 84–98) calls `synchronousLimitsInventoryV1` again for every owner directory. Owners are memoized, but each directory is re-listed. This is probably quadratic for the 5,571 units.
4. **Lock check over 5,603 manifests.** `🔒️lock/🟦️.ts` parses each manifest with `bunToml` and loops per workspace. Lock objects are cached per workspace, so this is probably tens of seconds at most.
5. **Crate measurement of 200 crates.** `limitsCratesV1` runs `limitsMeasureCrateV1` (closure walk, `readdirSync` per folder) for each crate on page 1.
6. **Telemetry and store reads.** `limitsTelemetryPeaksV1` and `limitsRecordsV1` read `units-*.jsonl` (up to 32 MB each) and the store memory files.

## 🛠️ Suggested fix

- **Make the cap visible and paged.** Raise `maximumRows` or add a `--page` for rows, so the hidden 3 over and 47 near rows are shown.
- **Add per-phase timing** (inventory, file scan, module scan, lock, crates, telemetry) to the progress notices. Then fix the actual hot phase.
- **Remove the redundant inventory listing.** Share one inventory across module-path scan and crates instead of re-listing per owner.
- **Batch `canonicalize` checks** in `admitted()` (one per root, or a cached `realpath` of each directory) to cut the sys time.
- **Keep the exit code** as is. It is correct for the current code.
- **Fix the 53 `#[path]` mounts** by generating `🤖️generated/` inputs, or by removing the dead mounts. Do not treat them as source bugs without that check.

Raw output: `🗑️generated/limits-all.txt` (EXIT=1) in this ticket folder.
