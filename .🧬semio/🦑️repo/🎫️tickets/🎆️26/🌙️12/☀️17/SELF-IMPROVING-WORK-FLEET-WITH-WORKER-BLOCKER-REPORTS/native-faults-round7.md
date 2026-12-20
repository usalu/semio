# Native-stage faults, round 7 (2026-12-19 05:30 CET)

## 1. g1-m16-186, g1-m16-215 (and m06, m21): not memory pressure, the stage wrapper crashed
- Evidence: the failed logs of m16 (04:12), m06 (04:18) and m21 (04:07) all end in `TypeError: undefined is not an object (evaluating 'policy.stages.some')` at `🏃️wrapper/🟦️.ts:28`, a Bun crash banner, and then the supervisor line "the stage process N is gone: it left no exit file and no signal was recorded ... SIGKILL ... system under memory pressure". The wrapper died on its first disk-deferral check, so no exit file existed; the supervisor guessed jetsam.
- Source: the tree already reads `schema.definitions.Stages.const` (fixed 12-18 21:21); the three workers ran an older wrapper. m16 has since left native (now `dependencies`, memory-low hold, a correct wait). No JetsamEvent evidence exists for any of these stages (the only report on the coordinator is of 12-16). So no memory-preemption (exit 75) classification is warranted for them.
- Fix at the source, two parts:
  - `🏃️wrapper/💥️crash/🟦️.ts` (new): `installWrapperCrashExitV1` makes an uncaught exception or unhandled rejection of the wrapper itself print the error and write the exit receipt with status `wrapperCrashExit` (70, schema Policy), so the supervisor reads a real exit status instead of a vanished process. Installed in the wrapper right after `end` exists.
  - `readyWrapperCrashOfV1` + a 4th parameter of `readyVanishedLineV1` (`🚦️ready/🟦️.ts`): when a process does vanish and the log ends in a crash banner after an error that names the wrapper, the line says the wrapper crashed (both languages) and never blames memory pressure or an outside SIGKILL.
- Tests: `🏃️wrapper/💥️crash/🧪️tests/🟦️.ts` (2), `🧪️tests/🪦️vanished/🟦️.ts` (4, two new). A real Bun probe confirmed `uncaughtException` fires for a crash after top-level await.
- A genuine jetsam kill remains the old "vanished" line with the outside causes listed; nothing in a supervisor can prove it, so it is not reclassified.

## 2. g1-m02-87: a real disk condition, now a typed resource backoff
- Evidence: `availableBytes 22.79 GB < floorBytes 24.51 GB` (8 percent of 233 GB, requested 4 GiB, held 0). The host was 1.7 GB below its own floor, so the refusal is correct accounting, not a geometry bug (the admission needs only min(request, 1 GiB) above the floor since the shrunk admission of `apfs-commitment-faults.md`; m02 now sits at ~24 GB, on the floor).
- Defect: the refusal surfaced as "Internal error" and counted as an ordinary `stage-failed`, raising a blocker per sighting instead of reclaiming and waiting.
- Fix (`🚦️ready`, schema first): Policy `hostRoomPattern` (reads reason and the three measured byte values from the typed `HostCommitmentRoomError` line), the refusal substring added to `noSpacePatterns` (so the loop runs its once-per-stage reclamation sweep of every build-owned cache and one retry), new code `host-room` (type, Texts en/de naming available, floor, held, reason; schema enum; `resourceBackoffCodes` so a later digest still honours the backoff; `refreshKeepingFailureCodes`; blocker-report `ignoredCodes`, since a low disk is no defect to rank). `readyHostRoomV1` is the reader.
- Tests: `🧪️tests/🪙️host-room` (real `HostCommitmentRoomErrorV1` messages, TS equals a Python reading of the same schema pattern), loop test in `🧪️tests/🟦️.ts` (76 pass), `🧮️stage-need/resource-retry` row for `host-room`.

## 3. g1-m13-276, g1-m18-351: "Fresh host commitment target required"
- That plain text is thrown nowhere in the tree; the typed `HostCommitmentTargetRefusedV1` replaced it. The last sightings (m13 21:58, m18 22:48 on 12-18) predate the dead-birth retirement and leftover adoption (`🪬️adoption.ts` 22:41, `💀️birth.ts` 22:43). m13 is ready since 23:36; m18's native now fails differently (promotion, see g1-m08-77). Commitment and birth suites: 51 pass. Resolved by the earlier fixes (`commitment-target-and-geometry.md` sections 1 and 4).

## 4. g1-m13-365: "Exact original parent child allocation required: no funded child at .../p-16c1... below .../p/m"
- Source: `readNativeStorageMountedChildV1` refuses a child the parent journal no longer funds. `unfundedChildDecisionV1` turns that into `orphan` (detached on the final attempt, or attached and unheld) and `retireOrphanChildOfRosterV1` removes the sibling `p-<hash>`; the cleanup command was last edited 12-18 23:38, after the last sighting (23:29). m13 passed native afterwards. `🎛️command/🧪️tests` 11 + 3 pass.

## 5. g1-m06 "Original underlying placeholder directory required (4bdcfd6b)"
- The round-6 note named the Rust file; the failing stack is the TypeScript `observeNativeDirectoryStateV1`. Verified in the tree: that text no longer exists in TypeScript; a lost placeholder is the keyed refusal `storage.directory-partition-placeholder-lost`, and `nativeFixedPartitionVerdictV1` routes `placeholder: "lost"` to `rebirth` (`🌱️birth/🟦️.ts`). Tests: placeholder + recovered-placeholder 3 pass, self-heal 4 pass. m06 runs an older generation and is now in `dependencies` (past native); its current native failures were the wrapper crash of section 1. The Rust grow tool still returns the string as an `Err` for its own measurement; unchanged, it is not on this path.

## Not fixed / observed
- `📣️blocker-report/🧪️tests/🟦️.test.ts` "cause line ... equal to the Python model" fails on a `snapshot-changed` vector (unrelated to this change; a summary rule or vector in flux).
- m02 still has a live holder of `~/.l/3f08/x/p` (typed refusal "retired once the holder ends"); not a code fault.
- No worker run; fixes reach workers with the next promotion.
