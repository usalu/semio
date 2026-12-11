# TP: Trampoline Crash `claimBackgroundPromotionV1 is not a function` (12/10 13:28)

## Cause (1)
The export existed and was reverted by a stale writer. At 13:16:29-30 replica origin g1-m08 replaced three files of `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/` with older content and the displaced newer copies sit in `.cache/f/lost/1796902935523-00001{2,3,4}-g1-m08/`:
- `📤️promotion/🟦️.ts` (lost claimBackgroundPromotionV1, nameBackgroundPromotionV1, promotionLeaderLivesV1, load-verdict cache, `satisfied` hook of withPromotionLockV1, leaseGroupPointerV1)
- `🔣️.json` (lost promotion.verdictKeep, lock/stage texts `joined`, `background`, `waiting` with limit)
- `🧬️schema/🔣️.json`
The trampoline (04:33) and test (04:33) were never reverted, so for 12 minutes they imported what the module no longer exported. The restored promotion file is byte-identical to the verified code snapshot `.cache/f/code/5f69e623.../files/...` (12:50).

## Done
- Restored the three files from `.cache/f/lost` (live files were unchanged since 13:16; json == code snapshot, promotion == code snapshot).
- Root fix, layer 1 (`🚦️trampoline/🟦️.ts`, `startBackgroundV1`): the lazy `import("../📤️promotion/🟦️.ts")` was the only unguarded live import; it now checks both exports are functions and, on any import/link/claim error, says the typed en/de `promoter` notice and the command runs the stored snapshot instead of crashing.
- Root fix, layer 2 (new `🚦️trampoline/🛟️fallback/🟨️.mjs` + `🔣️.json`, wired in `🚪️door/📜️script.ts`): the door imports the store reader and the trampoline from the live tree. If that import fails (module does not parse or link), a Node-builtin-only fallback reads only the store (current.json, kept `previous` digests, content-addressed loaders, receipts), prints a typed en/de notice (its own JSON, not the live policy) and starts the current sealed generation exactly as the trampoline does (snapshot on fd 3, start report on fd 4); if that generation does not start it tries each previous one; none starts: exit 75 with typed notice.
- Tests: new `🧪️tests/🛟️fallback/🟦️.ts` (3 real-process tests with fixture `🧫️fixtures/📜️fallback.ts` whose live module has a missing export: current generation runs + en/de notice, German-only language, corrupt current falls back to previous, no store gives exit 75).
- Single-flight contract vs older laws: added `waitingPolicyV1` (agedMilliseconds 0) in `🧫️fixtures/🟦️.ts` and used it in `👥️processes/📜️child.ts` and `🔀️interleavings/🟦️.ts`; those laws test waiting, the new follower-joins path (status busy) is covered by single-flight.

## Verified by running (bun test, per file)
- single-flight 3/3, verdict 5/5, trampoline 15/15 (51 s), fallback 3/3, processes 4/4 (after waitingPolicyV1), workspace, closure, partition, exit, native-bypass pass.
- store: 22/23 or 21/23, the failing ones ("tree that changes while captured", "keeps no live stamp") pass alone and fail only inside the loaded full-file run (flaky under host load 40+).

## Follow-up (coordinator: random-033 and the three failing suites)
Key finding: my first runs used `~/.bun/bin/bun` 1.3.14; the repo pins bun 1.4.2 (`package.json` packageManager, `repo tools list`; binary under `.cache/b/t/m/bun/<hash>/bun`). Run every sealed suite with the pinned one. Before/after, all with 1.4.2 unless noted:

- interleavings `random-033` (before: 1 fail on 1.3.14; the logic is runtime-independent): the CODE was right, the Python model was too strict. `served()` (unchanged since the old module; `README`/store law "a served follower leaves at once") means a follower leaves when a peer published a snapshot newer than the one it saw, even if the live tree moved again meanwhile (the next command promotes it; the snapshot is valid). The model only served when the pointer equalled the live tree and otherwise waited for the lock and promoted again. Aligned the model (`🧪️tests/🔀️interleavings/🐍️.py`: lock-attempt shortcut `current != seen`; unlock outcome served when `current == tree or current != seen`) and recomputed `expected` of the existing 400 cases in `🔣️.json` (same cases, same format; 14 changed: 033, 046, 085, 114, 153, 182, 217, 234, 263, 329, 359, 385, 394, 396). `explore quick` laws and the three negative controls still hold. After: 3/3 with `SEALED_INTERLEAVINGS=400` (all cases; the default only replays 160 and stops at the first failure).
- self-heal "Cannot find package ... /tmp": runtime artefact, not fixtures. On 1.3.14 Bun's resolver error is not an `Error` instance, so the authorizer capture did not wrap it with the importer chain (and the late-install loader case hit a stale resolver directory cache). On 1.4.2: 24/24 with no change (I tried a hardening patch in the authorizers module, then reverted it as unneeded).
- refusal-text: stale test. `sealedErrorTextV1` documents "once when every language renders it the same" (it de-duplicates by design); the test expected `plain failure\nplain failure`. Test fixed to `plain failure`. Before 1/2, after 2/2.
- verification (3 fails on 1.3.14: "Failed to connect" was the runtime; 2 remained on 1.4.2): stale tests against the later verified-promotion design. Staging is parallel (`stageParallel`) over one read session and a moved tree is repaired by restaging (`restageAttempts` 2), so a stage function that moves the tree after the door no longer yields incoherent candidates, which is correct behaviour. The two invariant laws ("candidates that disagree on a shared file", "a file added to a shared directory") now run with `parallel:1` and `restageAttempts:0` (`unrepairedV1` in `✅️verification/🧪️tests/🟦️.ts`) so they still test the refusal invariant; repair has its own laws. Before 27/29, after 29/29.

Final run, pinned bun 1.4.2, every sealed suite: self-heal 24, workspace 2, processes 3, closure 3, interleavings 3 (400 cases), partition 2, store 23, trampoline 15, refusal-text 2, exit 1, native-bypass 2, fallback 3, single-flight 3, verdict 5, verification 29: 0 failures. (The earlier store flakes were also 1.3.14.)

## Not done / open
- The fallback does not pin kernel partitions; it runs the door only (enough for commands the door serves directly; kernel-routed commands may refuse without a pin). Tested only on the fixture store, not the real one.
- Nothing promoted or installed. INSTALL REQUEST (TP): after 14:13, promote door + trampoline + fallback (`🏛️sealed/🚦️trampoline/🟦️.ts`, `🛟️fallback/*`, `🚪️door/📜️script.ts`, restored promotion/json/schema); until then the live restore alone removes the crash.
