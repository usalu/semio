# Why no worker sweeps the crates

31 December 2026, about 03:00 to 03:15 local. Read only. Paths under `…/📚️library/🏗️build/`. MEASURED = record, READ = code, INFERRED = my conclusion.

## Verdict

- No worker compiles because `unfitLoadPerCore` is 0 (`🏥️compile-health/🔣️.json:11`, set on purpose 28 Dec 01:26). Behind it lie more reasons; the largest: a round starts over at every new revision, so it cannot finish.
- There are **two programs**. The role `compile-health` runs `fleet schedule` (record `compile-health.json`, board `--section=health`, the 688 entries). The board "2 broken, 9 ok, 5,039 unchecked" is `fleet broken sweep` (`broken.json`), and I found nothing that starts it. Lifting the brake does not move that board.
- `compile-health-memory-stage` must not land as it is (section 5).

## 1. How it is meant to work

| | compile-health round | broken sweep |
|---|---|---|
| Starter | sidecar role: one round, exit, again after 90 s (`…🛰️sidecar/🏥️health/🟦️.ts:16-27`) | only the command `fleet broken sweep [--once/--watch]`; no caller found |
| Compiles | every crate `check --keep-going --tests`; wasm crates `check --lib --target wasm32-wasip2` | changed crates and dependents `check --keep-going --tests`; whole workspace if >40, if `Cargo.lock` changed, or last sweep >24 h; TypeScript `typecheck` |
| Unit of work | job = up to 24 crates of one workspace; `tests` before `wasm`, by path (`🟦️.ts:98`) | one command |
| `--jobs` | min(8, ⌊min(6144, free)/1536⌋) | free minus 2048, same divisor and caps |
| Class, lane | capacity `background`, nice 19, snapshot lane `compile-health` | nice 19, no class set, lane `broken-sweep` |
| Where | own machine; no offload flag passed | own machine |
| Writes | record per machine after every job; one ticket per broken check | board per machine |

- Command of both: `repo cargo --store=shared --configuration=prototype -- check …`.
- **No plain native library check** in the round: `--tests` checks a library with `cfg(test)`, and the plain form only if a test or binary needs it (cargo behaviour, not tried here).
- Health board: newest revision only, rows united, freshest wins (`🟦️.ts:195`). "ok" = count of crates of done jobs without a row; there is no ok row.
- Broken board: per crate the newest judged row of any machine wins (`💥️broken/🟦️.ts:198-207`). `ok` = built, `blocked` = a dependency broke, else `unchecked`. An `ok` never ages; it is redone when the journal shows a change of the crate or a dependency. `staleSeconds` 3600 concerns boards.
- Revision = newest landing, or a new 12 h window (`🟦️.ts:91`).
- **688 against 5,050:** 688 are job ids (193 workspaces; 644 tests, 44 wasm), kept from all old crate groupings, not crates. A full round plans 798-890 jobs (MEASURED, m19: 782 jobs = 8,107 crate checks). 5,050 are rows of the hub's broken board (crates and TS units).
- The hub's broken board: last sweep 18 Dec, `mode workspace`, 655 s, `crates 0`, `code -1`, 374 units dirty. All 11 judged rows are TypeScript. INFERRED: the Rust check never returned a verdict there. g1-m07's board has 0 rows.

## 2. Why no worker sweeps now

### 2a. First stop per machine (MEASURED, records and `sidecars.json` 03:02-03:07)

| Machine | Stop | Code |
|---|---|---|
| hub | coordinator compiles nothing (on purpose) | `💪️fitness/🟦️.ts:27` |
| m01, m03 | disk 5.5 / 2.9 GiB, floor 8 | `:28` |
| m02, 06-08, 10, 11, 14-18, 20-22 | load: "start below 0.0" (brake) | `:29` |
| m12, m13 | sidecars parked, roles waiting (records 22, 23 Dec) | gate `parked: true` |
| m04, m05 | records not written since 24, 29 Dec | - |
| m19, m09 | no sidecar record (m19 health record 8 Dec; m09 none) | - |

- `planned 0, jobs []`: all current records are unfit, and `planned` is the maximum over them. The equal `startedAtMs` (23 Dec 18:02) is copied from the last fit round (`🏃️round/🟦️.ts:159,168-173`).
- m02, m08, m18 also logged "no fleet store yet" at 01:57Z (store gate). Not permanent; cause unknown.
- Stop nothing here: drain marks (compile-health never reads them); `✋️holds/🔣️holds.json` (holds readiness stages, not this role).

### 2b. What comes next once the brake is gone

1. **Never finishes (READ; effect INFERRED).** "Done" counts only for the current revision (`🏃️round/🟦️.ts:158`). Every landing (416→418 during tonight) starts the plan again at its first job; late workspaces are rarely reached. A text digest is used only for failures.
2. **Double work (READ).** 900 s after round start every machine takes every open job, in the same order (`🟦️.ts:120`).
3. **Slow and dying jobs (MEASURED).** Old records: m12 10,713 s, 4 jobs, 0 done (one hit 2,400 s after 1,267 s waiting); m05 6 failed in 1,534 s; m04 217 failed. Log of 28 Dec: 2 of ~890 done in one night.
4. **Stale installed `repo` (MEASURED old; today unknown).** All 217 of m04 (21 Dec): "Repository Cargo ingress unavailable: the installed repo is older…" (`⌨️command/🦀️cargo/🦀️.rs:18`). It is not a refusal, so crates show `blocked`. Today m07 says it keeps an older installed command, and the self-reinstall stage is held.
5. **Memory (READ).** `free` is read once per round, not per job (`🏃️round/🟦️.ts:200`). On 16 GB: up to 4 compilers.
6. **Disk** 8 GiB: m01, m03 now. `repo cargo` refuses with exit 75 (disk, capacity); the job goes elsewhere.
7. **Busy (READ).** Memory guard hold, a non-background capacity waiter, a compiling interactive grant, or a foreground scheduler job: no start; running job dropped after 3×15 s, its work lost (`:115,:177,:191,:215`). How often: unknown.
8. **Load** 1.5 per core was the old limit; tonight's loads 0.2-1.5.

### Memory of one round

- One command: up to 24 `-p` crates and all their dependencies, `--tests --keep-going`, `--jobs` ≤4. `--keep-going` only goes on after errors. `check` links only build scripts and proc macros.
- By its code: booking basis 4 × 1,536 = 6,144 MB. MEASURED (log 28 Dec): compilers max 3.2 GB, 99 % below 0.8 (arithmetic: 4 × 3.2 = 12.8 GB, never observed). The same log 02:36 names one 9.0 GB step (`semio-os-mcp-plugin-runtime`, a build).
- The log's 01:28 correction holds: the cause of g1-m06's jump is **open**.

## 3. The wish against the code

| Wish | State |
|---|---|
| one crate at a time | missing: 24 per job; broken sweep one command for all |
| only while no person's call waits | exists in the round (`healthBusyV1`, `:115`), judged by class, not by "a person"; broken sweep: missing (only nice) |
| changed in last 3 days first | missing. Cheap source: replica journal (`📜️change-journal/🟦️.ts:27`), landings |
| then most dependents | missing. Source exists: `repo affected --dependents`, `brokenDependentsV1` (`💥️broken/🟦️.ts:124`) |
| then the rest | missing: fixed path order |
| ok rechecked only on change of crate or dependency | broken sweep: exists, but nobody runs it, and full after 24 h. Round: missing (per revision) |
| owner of last change known | partly: sweep row `lastEditor` = machine, time, file (not person or session); round: up to 3 landing lanes as `blame` |
| told within the hour | missing. Channels exist: tickets (round, on), `repo fleet agents send <origin>` (catalog:2575); neither program sends a message |

## 4. Keys against normal work

- Same profile, store and arguments as the landing gate's check. Own snapshot lane, so own target folder.
- INFERRED, not measured (no real run since 23 Dec): units pass through the unit cache. `check` units (metadata) can serve only other `check`s with equal features and cfg, not build or test. Proc macros and build scripts are full units and could serve more. 24 `-p` crates at once can unify features differently from normal calls.
- A compile inside the snapshot root adds `⟨snapshot-frame⟩` to the key (`⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts:195,278`); another note of tonight puts this mark at 9 % of differing pairs. Whether it applies to the round: not checked.

## 5. `compile-health-memory-stage` (read, not run)

**Removes:** the brake (→1.5); per-job memory (1 compiler per 16 GB, free re-read, watch, stop after 2); the 900 s free-for-all (one owner, silent machines redrawn, `running` marker); spreads starts; skips a machine whose sync is behind.
**Does not:** restart per revision, order, 24 per job, disk, stale `repo`, plain lib check, messages, broken sweep.
**New stops:** only `origins` g1-m16, g1-m20 take part. A compiler needs 2,048 + 3,584 = 5,632 MB free; MEASURED `memory.json` now: m16 4,126, m20 4,555 (so neither would start); only m02, m08, m14, m18 of the 16 workers have it. m20 is drain-marked for unsent files.

**Old schema (question 1).** All objects are closed. A record with `running`, `memoryStops`, `untilMs` or code `memory`/`behind` is **dropped whole**, silently: by the TS reader (`healthReadRecordsV1`), so old code does not see that machine's done jobs; and by the Rust status reader, whose schema is built into the installed binary (`…📥️readers/🏥️health/🦀️.rs:17,117`), so `--section=health` loses the machine (all of them: no section). No role ends; a writer checks only its own schema. The broken board is unaffected. The fleet-status schema (`HealthUnfit`: disk, load) is not updated; I saw it checked only in tests.

**Unfinished or wrong (question 2).** All imported new functions, texts and schema entries are there, but:
- `⌨️command/🟦️.ts:29` (not in the stage) still calls `healthFitnessV1(machine.origin)`; the stage takes no argument: type error.
- `🙅️refusal/🟦️.ts` passes 3 arguments to the live `🐍️.py`, which reads a 4th (`sys.argv[4]`): test fails. Its `.py`/fixture were not adapted.
- `💪️fitness` and `🙅️refusal` have old bases (live differs): the stage **removes the hub's coordinator rule** and its test. The hub has room for 2 compilers.
- Fleet-status schema missing (above). Never tested; type check unknown.

**`failures` against live (question 3).** One change in the policy: new list `notices` (lines starting `[capacity]`/`[tools]`; "case-sensitive compiler partition is unavailable"; "unit cache chain is unavailable"; "cached native compile failed without"). All other values and `🚧️failures/🟦️.ts` are unchanged. In `healthFaultV1`: (a) these lines are no longer the fault text (live drops only `[capacity]`); (b) "has no manifest" and "leaves the repository" now count as cause lines. Effect: failures are named by the true error; where a dropped line was the only hint, refusal, pause and block are now judged on other text. Memory stops are new and use the refusal path, not `failures`.

## Unknown

- What a round costs today in time and memory; whether installed `repo` binaries accept today's Cargo contract.
- What starts the sidecars after m04/m05/m12/m13 stopped, and why m12/m13 are parked.
- Why the hub's last broken sweep gave `code -1`; who ran it and m07's.
- Whether the round's units are stored and reused.
