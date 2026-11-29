READY (typecheck by the train's gate): SP/H219/stage-capacity (worker typecheck PASSED on g1-m15 at 08:16, 67.9 s, before the 08:32 ban on budget-table windows, on the same TypeScript bytes; tests 56/57 on overlays, the 57th is a live host red, see table; Go 1/0 on g1-m07)
READY (typecheck by the train's gate): SP/H219/stage-ownership (after stage-capacity; same typecheck run covered the cumulative chain; Go test 1/0 g1-m07)

SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad. Stages rebuilt 11/29 ~08:55 by `python3 -I T/🧰️scripts/H219/redo.py` (+ `bun SP/H219/syn.ts SP/H219/merged`: 123 files parse). Bases vs live at 08:58: stage-capacity 59/59 current; stage-ownership 32 current, the 10 others are capacity's own outputs (expected).

## Typecheck honesty
- The only typecheck that ran is the cumulative land typecheck (both stages, 122 files) of 08:16 on g1-m15 (passed 1/0, 67.9 s, budget table restored byte-identical). The 08:32 addendum forbids the window afterwards; no new one was run, tc6 had already ended.
- Manifest diff of that run against today's stage trees: README.md (t row 8 -> 6 GiB, see below), the live Go unit test tickets/tests/unit/go (stage-ownership), and build/policy.json (another lane landed refusal keys in live at 08:48; the stage merged them). No other TypeScript byte differs. The train's gate typechecks again in an overlay.

## Test table (57 TS files on overlay s8 on the coordinator, one at a time, SEMIO_TEST_FILE_OFFLOAD=never)
- 54 passed on s8. Reds and verdicts:
  - t48 ledger/model documentation: STAGE FAULT, fixed. README and its German twin said tools `at least 8 GiB`, the policy needs 6 GiB on every platform. redo.py now writes 6 GiB. Passed (3/3) through `SEMIO_CACHE_LAW_ROOT` holding the staged README (byte-identical to the staged tree) plus live build-guide.
  - t68 unit-cache tests: PROOF ARTEFACT. make-proof.py's code scanner mistook a regex literal `"([^"]+)"` for a string and skipped the rewrite of `resolve(import.meta.dir,"../../...rust-toolchain.toml")`; scanner fixed (regex state). Passed 29/0 on overlay s9.
  - t77 unit-cache gc tests: LIVE HOST RED, not the stage. `gcCapacityBytesV1(root,1000 GiB)` returns this host's volume (1.99e12) because the volume is larger than the argument. The live file with no stage: 17/0 on a worker (b2), the same failure 16/1 on the coordinator. Not a stage fault; the test depends on the host volume being below 1000 GiB.
- Voided verdicts redone on s8: doctor probes, ticket-generated, unit-cache store contract (t56 scenario 10 now passes), local-outputs, t127/t147/t149/t135: all passed.
- Files after t99 (t101..t160, purge): all passed.
- Go (tickets module in a scratch world with its own go.work): needed two proof-tool fixes (the world now includes the transitive local modules, e.g. yaml/statutes) and one STAGE FAULT: the live unit tests `TestFinishTicketPurgesOnlyOversizedGeneratedOutput` and `TestFinishTicketLeavesGeneratedOutputOfALiveWriterAlone` assert the oversize/fresh-file rules that stage-ownership replaces. redo.py now replaces both with `TestFinishTicketTakesTheWholeGeneratedFolderOfTheClosedTicket` (the registered-writer rule is tested in tests/purge-generated). Run `Purge|LiveTicketWriters|FinishTicket|ReopenTicket`: 1/0 on g1-m07.

## What changed (all in T/🧰️scripts/H219)
redo.py (README rows; unit test replacement), make-proof.py (regex-aware scanner), go-test.ts (transitive world, failure lines surfaced, wider -run). Deleted tc.sh and tc-local.sh (they edit the live budgets table). Proof overlays, generated folder, and tc-e36231b3cb removed.

## Not covered
- 32/33/40 GiB scratch-image measurement: stays OPEN. `repo fleet status --json` exposes no per-worker free disk, g1-m02 reports disk-full, m03 had 29 GiB; the coordinator is excluded.
- Whole Go module run (other modules' fixtures are not in the scratch world), `repo land check`, real apply on an image, executor against a real image, collectors for d g p t n o l and the CAS (as in result-H219.md).
- The TS files were not re-run after the README/Go/policy changes except t48 (law root), t68 and Go; the others do not read those.
