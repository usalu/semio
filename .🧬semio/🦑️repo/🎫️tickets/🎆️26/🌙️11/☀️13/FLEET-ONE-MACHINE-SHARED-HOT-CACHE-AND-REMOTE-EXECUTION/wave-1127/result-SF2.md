ready to land: /Users/ueli/semio-wave-sp/1207/SF2/a (queue line 12 right after SF1c, `after SF1c`; precheck SF2a OK). SF1c stage also amended (one test file, see below).

# SF2: worker workspace/native stages start from a sealed tree, not a torn one (12/07 23:50)

## What exists (checked, nothing duplicated)
- The `sealed` words in the repo are the sealed IMPLEMENTATION snapshot (`🏛️sealed`, `.🧬semio/🦑️repo/⚡️cache/implementation`, RX4 promotes it per replica cut) and the sealed tool images. They hold repo tool code, not the checkout the build reads; `repo fleet status --json` `sealed` (`mode sealed, entries 11, drifted 11`) is that store. RX4/FI2 already cover its per-worker promotion.
- The source snapshot (`📸️snapshot`, "Capturing a consistent source snapshot", content digest `sha256:e4b53691a094`) freezes only the project graph read for `run-many` (mode `digest`: "the command then runs on the working tree"). Freezing the whole command (`root` mode) for run/run-many is H466, held since 12/02 (HIGH RISK, needs a live smoke + rollback). SF2 does not touch it.
- Overlap: SF1c (same two ready files, stack on it), FX2a (same two files, rebased onto its bytes), FX2c/RX3f no ready files. No other lane (AP1, RP1, LR1) touches the readiness loop.

## Root cause of the torn builds (m01, m08, m16, m17; m11, m12)
m01's stage log: the snapshot step succeeded ("187280 files, 2 rounds"), then `build:implementation-source` imported `🧭️selection` and the replica copy did not yet have `repositoryCommandReadsGraphV1`; the run ends with "184 of 187280 files this command used changed on the live tree while it ran". The supervisor started the stage the moment the memory gate opened, whatever the replicated tree was doing, and classified the fault as `stage-failed` (no pattern knew an import-shaped "is not a function"), so the worker backed off 10+ minutes instead of retrying when the tree settled, and nothing in the record said which tree it had built.

## Design (clean, schema-first, no flag keeps the old path)
1. Seal = content address of the replicated tree: the tree stamp the loop already reads (`<store>/v1/heads/`: one file per origin named by its journal position, identical on every machine that applied the same cut). `readySealDigestV1(stamp)` = first 12 hex of its SHA-256.
2. A stage that builds the checkout (`native`, `workspace`, declared in the new schema `🔏️seal/🧬️schema` `stages`) starts only from a held seal: the stamp has not changed for `settleMilliseconds` (30 s, measured: the live heads rest 20-50 s at a time). Otherwise the decision is `wait` with the new code `seal-wait` (Refusal en/de: "stage X waits for the next seal so that it never builds a half-replicated edit of a peer"), re-judged every 5 s; it never builds a torn tree and never gives up into a build. A stage in flight (adoption) is never held; a machine without a fleet store has no stamp and needs no seal.
3. The run record names the seal: `ready-timings.json` run rows carry `seal` (12 hex, schema `Timings`, only for sealed stages). Every other machine that built the same cut shows the same seal.
4. Failure marker: a failed sealed stage ends its tail with one en/de line "started from seal X; the replicated tree moved to Y while it ran, so a source fault above may come from a peer's edit that arrived meanwhile" (churn) or "did not move while it ran" (steady). So a failure from source churn is told apart from one of this machine.
5. Source faults become retry-after-settle: `sourceTransientPatterns` gain the import-shaped `(await import(...)).X is not a function` and the snapshot's own drift verdict "N of M files this command used changed on the live tree while it ran" (en and de texts of `📸️snapshot/📖️texts`). These now classify `source-transient`, which already retries a 15 s debounce after the tree changes instead of the exponential back-off.

Code: new module `🚦️ready/🔏️seal/` (`🟦️.ts` pure functions `readySealV1`, `readySealDigestV1`, `readySealedStageV1`, `readySealLineV1`; schema with policy and en/de texts; tests with fixture `🔣️.json` decided a second time by the Python oracle `🐍️.py`; loop test `🧪️tests/🔁️loop`), wiring in ready `🟦️.ts` (decision input `seal`, code `seal-wait`, timing `seal`, failure tail line), ready schema (code, texts en/de, Timings.seal, patterns), source-transient test rows.

## Stage ids
- SF2a `/Users/ueli/semio-wave-sp/1207/SF2/a`, after SF1c (and transitively FX2a-c). 9 files. Bases: ready `🟦️.ts` and schema are based on the exact chain tip (live + FX2a + SF1c merged, so a base that no queued stage has as tree file), because FX2a and SF1c touch lines my edits touch; this keeps both the precheck and the land a clean 3-way. Source-transient test base = live, my new rows sit at the START of the cases list so WS1f (appends at the end) still merges.
- SF1c amended in place (not in flight): + `🧪️tests/🧷️failure-log/🟦️.ts` (ending expectation "left no exit file" -> "no exit file, no recorded signal"). Found while testing the union: SF1c's new vanished text broke that existing test ("an early tools refusal survives later output and a lost wrapper": red with SF1c alone, green 10/10 with the fix). Without it SF1c would have been refused by its own gate.

## Proof
- Red (stage `a0`: tests only on live+SF1c): seal unit and loop modules `Cannot find module`, source-transient new rows `Expected true, Received false` (m01's import line).
- Green on union SF1c+SF2a (stage `u`): seal unit 4 pass (oracle agrees on 7 observations, 5 lines), loop test 6 pass (wait 6 polls then run; never-rests tree starts nothing in 40 polls; no store -> no wait; tail names churn en+de; import fault is `source-transient`), source-transient 4 pass (incl. the 5 new rows against the Python classifier), main ready test 62 pass (1 fail "a stage outlives the runner" only under load, passes alone twice and on live), timing-sender 2, refresh 14, failure-log 10 (with the SF1c fix).
- `repo stage typecheck u`: 0 errors in staged files (11 errors elsewhere, all `toEqual` overloads in untouched tests).
- Chain proof (stage `w` = live + FX2a + SF1c + SF2a, `repo stage test`, 535 s, passed): seal 4, loop 6, source-transient 4, stale-launcher (FX2a) 7, main ready 63, refresh 14, all pass, 0 fail.

## Not done / follow-ups
- SF2b (needs design owner): the stage still runs on the working tree after it started; a 20-min stage can still meet a mid-run peer edit. The seal makes the start consistent and the failure self-describing and fast to retry; running the whole stage in a frozen `root` snapshot is H466 (held). When H466 lands, the stage can name the snapshot digest it ran on next to the seal.
- SF1d (installer refusal names the path) is Rust (`legacy_dispatch`), needs cargo: skipped as instructed.
- Pre-existing: precheck reports FX2a `conflict:🚦️ready`, `conflict:🧭️replica`, `live-gone:eligibility` against the current live (peer drift), independent of SF2a; H445A0q has `chain-conflict:🧬️schema` (its own queue neighbours).
