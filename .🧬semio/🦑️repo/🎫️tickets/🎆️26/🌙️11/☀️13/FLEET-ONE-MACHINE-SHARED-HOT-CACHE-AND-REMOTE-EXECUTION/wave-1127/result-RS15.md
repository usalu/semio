ready to land: LS1c, H481d, H388f4c (queued 16:3x 12/04; chain G1c, A1c, N2d re-based)

# RS15 (12/04): restage of the three stages refused in B115344

## Why they were refused
- Cumulative runs of B115344 contained RG1 with a pre-landing `rust-change/🟦️.ts` (no `rustMountedRootsByCrateV1`). That caused the `schedule/🟦️.ts(5,39)` and `(7,39)` TS2305 and the `(116,67)` TS2345 in the H481c and H388f4b runs, and the `⚡️caching/🦀️cargo/🟦️.ts(8,148)` TS2305 in the FR1b run. They are RG1/FR1b faults (RS16, RG1b now exports it), not H481c or H388f4b. Live exports it.
- Rust failure of H388f4b and LS1b: `scheduler lost the job runner`, the very fault LS1 fixes. It is infrastructure, no crate verdict. H388f4 only removes one TRACE line in `cleanup-pumps/🦀️.rs`; its stage is byte-equal to its base on live, so it only needed a new id. Rust was not rerun here; it runs after LS1c lands.
- LS1b: `identity.test.ts(27,85)` TS2367 was really the stage's: `job.status!=="finished"` can never hold (jobs leave `state.jobs` when finished). Also live reds fixed in the same files: identity.test `identity?.pid/.start` TS2339 x2 (narrowing to undefined), handover.test `(40,69)` TS2769.

## LS1c
- Core, queue, schema, liveness, silent-alive law test: unchanged (bases equal live).
- `💾️store/🟦️.ts`: 3-way merged onto live (live added `load("writer"|"reader")` custody); base = live bytes.
- `🧭️invocation/🗓️schedule/🟦️.ts`: dropped from the stage; live already has the work context type and the typed `dependencyReadmission`, the old hunks would now be errors.
- Test fixes: identity (drop impossible comparison, `identity=undefined as typeof identity`), handover (`as "authority"`).
- Queue head, solo.

## H481d
- `component-pass/🟦️.ts`: 3-way merged onto live (prepared-cut scheduler selection, phase receipts landed); base = live bytes. Constraints and profile files unchanged.
- Fix inside: docstring of `cargoProfileOwnerRegisteredV1` sat between the docstring and the function of `cargoProfileConstraintsForOwnerV1`; reordered.
- New tests (independent oracle): `🎚️mode/🦀️profile/🧪️tests` registry membership vs SQLite table of the owners; `history-profile` test: stub workspace is keyed as isolated, not thrown.
- Queued after LS1c.

## H388f4c
- Stage unchanged (base == live); new id only. Queued after LS1c.

## Chain (store file re-based, ids bumped)
- G1b to G1c: store 3-way merged (base was LS1b's store, now LS1c's store), A1b to A1c: store merged on G1c's store, N2c to N2d: store entry dropped (it was byte-identical to LS1b's store, now equal to LS1c's). Syntax of the merged stores checked with `bun build --no-bundle`; their own tests run when they land.
- `after` columns rewritten: LS1b to LS1c, H481c to H481d, H388f4b to H388f4c, G1b to G1c, N2c to N2d, A1b to A1c (H445A0f, G1c, A1c, N2d, R8b, SC1 and others). No old id remains in the queue.

## Proof (one overlay of the union of the three, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0; deleted)
- Tests green: silent-alive 4, identity 1, handover 6, pause 19, lock-queue 8, heartbeat 3, mode/profile 20, rust-change 24 (the one test red in the batch passes), history-profile 8.
- Stage-restricted typecheck of the 15 staged scripts plus importers (82 files, 67 importers): 7 errors, all unrelated live reds.
- Same check on plain live (the 13 existing staged paths restored to live bytes): 13 errors; the stage removes 6 of them (identity x3, handover, pause/🟦️.test (69,45), heartbeat (20,32)) and adds none. Remaining live reds: consumption (103,168), launcher history-profile (15,55), host-capacity cancellation scheduler tests x2, submission x3.

## Not done
- Rust gate of H388f4c (reactor-lifecycle) and G1c/A1c/N2d tests are not rerun here.
