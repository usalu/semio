# 📊 Audit: Replica Event Volume (2026-12-12, 03:03 CET)

Read-only audit of the replica journal under `/Users/Shared/semio-store/v1/`. No store, worktree or policy file was changed. The only file written is this report, plus the tally script and its JSON output in this ticket.

## Method

- Journal: `origins/*/segments/*.jsonl` (1,749 segment files, 7.05 M lines in total). Blank lines (251) skipped. Each line is one event with `hlc`, `operation`, `path`, `sha256`, `bytes`.
- Window: last 60 min = HLC `1797037415858`..`1797041015858` ms (02:03–03:03 CET). 24 h window for context.
- Script: `audit-event-volume.py` (ticket root, input file, keep). Output: `🗑️generated/audit-volume/w60.json` and `w1440.json` (generated, delete at ticket close).
- Policy check: `🚧️boundary/🟦️.ts` (`ignoreWatchEventV1`, `sharedV1`, `gitSharedV1`, `LOCAL_ONLY_POLICY_V1`), `🌿️git/🟦️.ts` (`INDEX_PREFIX_V1`, `indexRealmV1`), root `.gitignore`, and `git check-ignore --no-index` (read-only) on sample paths.

## Summary

1. **The last hour is quiet.** 732 events in 60 min, 693 in the last 20 min. 651 of the 732 come from `g1-m10`, 70 from `g1-server`. Every event is a `put` of ordinary source or ticket text. No build output, cache, log, `node_modules`, target dir or `🗑️generated` path appears in the window.
2. **The fleet is not producing events faster than the workers apply them.** The 24 h total is 1.16 M events, but the rate fell from 368k/h (Dec 11 03:00) to under 1k/h since 19:00 Dec 11. The large volume is historical.
3. **The "+14,349 events in 20 min" for m10 is not journal production.** m10's `attest.json` `queue.incoming` moved from 812,923 (02:42) to 827,272 (03:04), a difference of exactly 14,349. The journal wrote 693 lines in that same 20 min, so the queue grew about 20× faster than new writes. `queue.incoming` is `replica.queue.size` (queued paths, including locally queued ones), so the growth comes from m10's own queueing, not from the store.
4. **The real backlog for m10 is old.** Its cursor on `g1-server` is segment 633 of 1,461. The 829 segments it has not read hold 3.38 M lines (1.13 GB). The estimator `estimateEventsBehindV1` gives 3.39 M, so the estimate is accurate. Those segments were written mostly Dec 10 12:00–16:00 (about 2.0 M lines) and Dec 11 02:00–06:00 (about 0.8 M lines).
5. **Two leaks/producers need a policy decision**, not a cleanup: the checkpoint refs under `.git/refs/codex|copilot` (allowed by `gitSharedV1`), and the `.cache/f/index/` stage realm (an explicit exception to the local-only `.cache/f` rule). Details below.

## Last 60 minutes (02:03–03:03 CET)

Totals: 732 events, all `put`, 712 distinct paths, about 9.1 MB.

| Origin | Events | Bytes |
|---|---:|---:|
| g1-m10 | 651 | 3,537,861 |
| g1-server | 70 | 5,558,829 |
| g1-m08 | 7 | 780 |
| g1-m05 | 4 | 6,047 |

Events per minute peaked at 452 in the minute 02:53 (one burst from g1-m10), then 199 at 02:52. This looks like a bulk publish or a snapshot replay, not a steady writer.

Top 30 directories (first four path components):

| # | Events | Directory |
|--:|---:|---|
| 1 | 134 | `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot` |
| 2 | 109 | `🧰️framework/🔨️modules/🧵️job/⏱️context` |
| 3 | 58 | `🧰️framework/🔨️modules/🛂️manifest/🧪️tests` |
| 4 | 53 | `🧰️framework/🔨️modules/🚪️io/⏱️control` |
| 5 | 39 | `🧰️framework/🔨️modules/🧮️math/🎯️sampling` |
| 6 | 27 | `🧰️framework/🔨️modules/🚪️io/🔤️base64` |
| 7 | 26 | `🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests` |
| 8 | 23 | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts` |
| 9 | 19 | `🧰️framework/🔨️modules/🧪️test/🎮️mutation` |
| 10 | 18 | `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface` |
| 11 | 17 | `🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema` |
| 12 | 14 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26` |
| 13 | 10 | `🧰️framework/🔨️modules/🛠️tool-machine/📦️packages` |
| 14 | 10 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts` |
| 15 | 9 | `🧰️framework/🔨️modules/🚪️io/🧬️schema` |
| 16 | 9 | `🧰️framework/🔨️modules/🛂️manifest/🕹️actions` |
| 17 | 9 | `🧰️framework/🔨️modules/🛠️tool-machine/🔗️read` |
| 18 | 8 | `🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference` |
| 19 | 8 | `🧰️framework/🔨️modules/🧵️job/⏱️budget` |
| 20 | 7 | `🧰️framework/🔨️modules/🛂️manifest/🪟️view-context` |
| 21 | 7 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts` |
| 22 | 6 | `🧰️framework/🔨️modules/🛂️manifest/🖼️view-model` |
| 23 | 6 | `🧰️framework/🔨️modules/🛠️tool-machine/⌨️typing` |
| 24 | 6 | `🧰️framework/🔨️modules/🧩️action-argument-resolution/🧪️tests` |
| 25 | 6 | `🧰️framework/🔨️modules/🧪️test/🧲️fixture-reader` |
| 26 | 5 | `🧰️framework/🔨️modules/🚪️io/📦️codec` |
| 27 | 5 | `🧰️framework/🔨️modules/🚪️io/🧪️tests` |
| 28 | 5 | `🧰️framework/🔨️modules/🛂️manifest/🔡️mutation-inputs` |
| 29 | 5 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts` |
| 30 | 4 | `🧰️framework/🔨️modules/🧬️schema/📦️packages` |

Most rewritten paths in the window (count, distinct origins, bytes):

| Events | Origins | Bytes | Path |
|---:|---:|---:|---|
| 5 | 1 | 1,039,490 | `.🧬semio/.../CLEAR-WORKFLEET-BLOCKERS/coordination.md` |
| 4 | 1 | 1,599 | `🧰️framework/🔨️modules/🚪️io/⏱️control/🧪️tests/🥣️companion.rs` |
| 2 | 1 | 135,476 | `🔁️replica/🥾️entry/🧪️tests/🟦️.ts` |
| 2 | 1 | 14,142 | `.../CLEAR-WORKFLEET-BLOCKERS/operator-actions-1211.md` |

Flags in the last 60 min: **none** in any category (ticket-generated, node_modules, target, build-output, cache, log, binary-artifact all 0).

## Last 24 hours (context)

Totals: 1,163,963 events (1,152,305 `put`, 11,340 `link`, 318 `delete`), 540,347 distinct paths.

By origin: g1-server 860,774 (74%); g1-m11 95,257; g1-m05 91,573; g1-m14 62,033; g1-m08 24,694; g1-m15 11,874; g1-m01 9,074; g1-m03 3,200; g1-m02 2,133; g1-m06 1,411.

By hour (events): Dec 11 03:00 367,977; 04:00 218,130; 05:00 129,774; 06:00 123,353; 15:00 83,383; 16:00 10,993; 19:00 451; 02:00 741; 03:00 3 (so far).

By top-level directory (events): `.🧬semio/🦑️repo` 477,718 (of which tickets 472,186); `.git/objects` 332,801; `✏️s/🔌️plugins` 127,462; `🧰️framework/🛍️products` 88,822; `🧰️framework/🔨️modules` 71,509; `🎓️teaching` 15,213; `.cache/f` 11,560; `🌎️hub` 9,865; `♻️mit-bestand` 8,079; `.git/refs` 7,507.

Largest ticket subfolders (24 h): `CLEAN-ARCHITECTURE-LAYERING-ENFORCEMENT/🪓️monolith-split` 17,892 (mostly `.py` 9,884, `.ts`, `.json`, `.sh`); `FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts` 10,133 (`.py`, `.ts`, `.sh`, 646 `.new` files); `WORKERS-READY-WITH-LOW-RESOURCES/workers` 5,878 (3,706 `.txt`, 117 `.stop`); `.../wave-1122-dist` 3,440; `.../wave-1127` 3,280; `GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3` 1,986 (`.mjs`).

Churn (24 h, events vs distinct contents):

| Events | Distinct sha | Path |
|---:|---:|---|
| 298 | 284 | `.../CLEAR-WORKFLEET-BLOCKERS/coordination.md` |
| 73 | 59 | `🔁️replica/🟦️.ts` |
| 40 | 33 | `🔁️replica/⚙️engine/🧪️tests/🦀️.rs` |
| 36 | 29 | `Cargo.lock` |
| 39 | 26 | `.../CLEAR-WORKFLEET-BLOCKERS/result-sw.md` |
| 29 | 23 | `.../BUILD-SEMIO-TECH-PLAY-ON-WORKER/worker-release-2026-12-08.md` |
| 33 | 21 | `🔁️replica/⚙️engine/🦀️.rs` |
| 24 | 18 | `.../BUILD-SEMIO-TECH-PLAY-ON-WORKER/replica-reentry-2026-12-10.md` |

Extensions (24 h): no extension 345,576 (mostly git objects); `.md` 192,834; `.json` 184,780; `.ts` 119,512; `.rs` 93,866; `.py` 80,826; `.sh` 24,855; `.txt` 23,887; `.mjs` 18,361.

## Flagged paths and policy check

Flag counts use substring rules over the path (`classify()` in the script). Results are after manual review of each flagged example.

| Category (24 h) | Events | Distinct paths | Verdict | Should be excluded already? |
|---|---:|---:|---|---|
| `🗑️generated` | 0 | 0 | Clean | Yes, and it is. `LOCAL_ONLY_POLICY_V1.names` covers it. |
| `node_modules`, `target/`, `dist`, `.nx`, `build`, logs | 0 | 0 | Clean | Yes. Root `.gitignore` covers them and nothing reached the store. |
| `target-*` names (30 events, 15 paths) | 30 | 15 | False positive: files named `target-run.mjs`, `target-layout.md`, not directories | No. These are ordinary files. |
| Binary artifacts (`.rmeta`, `.d`, `.rlib`, `.wasm`) in ticket folders | 10 | 5 | Real: cargo/build output written into ticket folders (e.g. `gate-g-tools/run/batch.d`, `...M2-engine-check.rmeta`), about 295 KB | Partly. `target/` is ignored, but `*.rmeta` and `*.d` in tickets are not. Should live under `🗑️generated`. |
| `cache` name hits | 14,029 | 12,298 | Mixed. 11,560 are real `.cache/f/index/` (below). The other ~2,470 are source directories with "cache" in the name (e.g. `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/…`, `hub/🗿️artifact-authority/…/🗃️verification-cache`). | No for the source dirs. The `.cache/f/index/` part conflicts with policy (below). |
| `.cache/f/index/` (g1-server only) | 11,560 | several thousand | Real, intentional: `INDEX_PREFIX_V1 = ".cache/f/index/"` is the replicated git-stage realm (`indexRealmV1`), which bypasses the `.cache` ignore. **Conflicts** with `LOCAL_ONLY_POLICY_V1.rooted = [".cache/f"]` ("the replica neither publishes nor applies nor deletes there"). 0 events in the last hour. | Policy conflict. Decide: keep and fix the schema text, or move the register realm out of `.cache/f`. |
| `.git/objects/**` | 332,801 | many | Shared by design (`gitSharedV1`: everything below `objects` except `tmp_*`, `alternates`, `.lock`). Biggest single producer: g1-server 158,525; g1-m11 95,128; g1-m14 59,439. Same pack file re-put up to 12× in 24 h (`objects/pack/pack-*.pack`). | Not by the current rule. Candidate for review: pack rewrites should be less frequent (repack cadence in `🌿️git`). |
| `.git/refs/codex/turn-diffs/checkpoints/*`, `.git/refs/copilot/checkpoints/*` | 7,507 | several thousand | **Should be excluded.** These are per-turn checkpoint refs written by AI tools. `gitSharedV1` shares everything below `refs`, so they replicate. g1-m05 (Windows) 5,452; g1-server 1,721. | No. Add to `gitSharedV1` as a private prefix (see R1). |
| `coordination.md` (ticket) | 298 | 284 versions | Intended to be shared, but rewritten about 5× per hour at 1.04 MB per version. Not an exclusion candidate. | Not excludable; reduce churn (R5). |
| Replica source and tests (`🔁️replica/…`) | 73 / 40 / 33 | - | Development churn in source files. Expected. | No. |
| `Cargo.lock` (root) | 36 | 29 | Generated but tracked. Expected churn. | No. |

## Backlog cross-check (g1-m10)

- m10 `attest.json`, now: `queue.incoming` 827,272; cursor on g1-server segment 633, byte 89,639; `sync` true. At 02:42 (brief) it was 812,923 (+14,349 in 20 min).
- g1-server head: segment 1,461, 3,158 events (`head.json`).
- Lines in g1-server segments 633–1,461 (829 files): 3,382,004. `estimateEventsBehindV1` gives about 3,394,646 (segments × 4,096 + head). The estimate is accurate.
- By HLC hour, those lines were written mainly on Dec 10 12:00–16:00 (about 2.0 M) and Dec 11 02:00–06:00 (about 0.8 M). The backlog is historical, not produced by the last hour.
- Journal production in the last 20 min is 693 lines. So the 14,349 growth in `queue.incoming` cannot be explained by new journal events. The likely source is m10's own queue (`replica.queue.size` also includes paths queued locally for publish). m10's worktree queue is not visible in the store; `phase.json` (old, Dec 11 10:47) shows 370,729 queued. Needs a direct look on m10 (`phase.json` / queue dump), not more store analysis.

## Recommendations

R1. **Exclude checkpoint refs from the git allow-list.** `🚧️boundary/🟦️.ts` `gitSharedV1` (around line 242): stop sharing `refs/codex/` and `refs/copilot/` (and any `refs/*/checkpoints/`). Keep `refs/heads`, `refs/tags`, `refs/remotes`. Expected effect: about 7.5k events per day, mostly from g1-m05. Add a test in `🚧️boundary/🧪️tests/`.

R2. **Decide the `.cache/f/index/` exception.** Either (a) keep the index realm and change `LOCAL_ONLY_POLICY_V1.rooted` text (`🚧️boundary/🧬️schema/🔣️.json`) to say the index realm is the one published exception, or (b) move `INDEX_PREFIX_V1` out of `.cache/f/`. Currently quiet (0 in last hour), so no urgent action.

R3. **Stop tool output in ticket folders.** Producers should write to `🗑️generated/` (CLAUDE rule). Affected: `workers/**/*.txt` and `*.samples.txt`/`*.p12.txt` (WORKERS-READY ticket), `*-dist/` folders (FLEET-ONE-MACHINE ticket), `.new` files (`🧰️scripts`), `*.rmeta` and `*.d` in ticket folders. If not fixed at the producer, add `*.rmeta` to the root `.gitignore` (safe). Do not add `*.d` (too generic, may hit source).

R4. **Git object churn.** Review the stage's repack and publish cadence (`🌿️git/🟦️.ts`). The same `objects/pack/pack-*.pack` is re-put up to 12× a day. Not an exclusion, a cadence fix.

R5. **Reduce `coordination.md` churn.** 1.04 MB rewritten about 5× per hour. Options: append-only event lines, or one file per writer. This is a process change, not a policy change.

R6. **m10 queue growth.** Inspect m10's queue directly: which paths are queued (local dirty paths vs journal entries). The store cannot show this. Do not change the estimator; it is correct.

R7. **Keep the local-only policy.** `🗑️generated` has 0 events in 24 h, so `LOCAL_ONLY_POLICY_V1` is working. Do not widen it.

## Caveats

- The "events" in the journal are `put`/`link`/`delete` lines, not replica queue entries. The queue (`incoming`) is measured separately by the worker and was not reproducible from the store.
- Flags use path-name substrings. Review was manual for the flagged examples; "cache" and "target" hits include false positives, reported above.
- `git check-ignore --no-index` was run read-only. It reports the root `.gitignore` verdict only; the fleet's own compiled matcher (`compileIgnoreV1`) was not run.
- The scan reads committed segment files as they exist now; segments are still being written. Numbers are a snapshot at 03:03 CET.
- No file in the store or the worktree was modified.
