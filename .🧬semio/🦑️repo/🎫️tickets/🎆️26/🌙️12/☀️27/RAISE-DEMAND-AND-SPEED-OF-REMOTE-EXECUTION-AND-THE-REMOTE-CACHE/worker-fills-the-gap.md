# 🕳️ A lagging worker fills the private copy of a staged job (29 December)

Marks: **measured** (ran here), **read** (code or an earlier report), **inferred** (concluded, not tried).

Short paths: `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `C` = `B/🌐️remote-execution/🚀️offload/🔬️checkout-test`, `W` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`.

## First: what "replica-behind" covers, and what it does not

- The cut a replica publishes is its **read** cursors, not what it has written. Native: `W/🔁️replica/🏃️daemon/🦀️.rs:669` ticks the cut from `replica.cursors`; TypeScript: `W/🔁️replica/🟦️.ts` (`liveCut.tick(replica.cursors)`, cursors moved in `ingestFollowSlice` before `applyQueue`). **read**
- So a worker whose cut covers the request but whose queue still holds paths passes `awaitCheckoutRevisionV1` today (`C/🧭️replica/🟦️.ts:222-242`; only the listed files are compared by digest). A test can run on the older text of an import and be green. The fill closes this for staged jobs. **read**, not tried on a worker.

## 1. Why is the receiving queue slow?

- A daemon turn applies once; on the slow workers the publish step was 82 to 94 % of each turn of 4 to 14 min (`coordinator-day-2026-12-26.md`, 12:05), and publishing re-read the whole journal (258 MB) several times (`publish-turns-2026-12-23.md`). **read**
- Applying itself was dominated by a full drive flush per file (64 %, local profile; changed since, `replica-apply-throughput.md`). NFS blob reads add to it. **read**
- Today's attestations: `applyMs` p50 8 to 20 s on most machines, m06 76 s, m17 99 s, m08 156 s, m07 300 s, m18 558 s. Queues: m07 729, m08 413, m18 565, m22 1,196, m05 132,328, m12 31,857. **measured** (single `attest.json` files)
- The 256 queued blobs a machine names: m07 3.9 MB, m08 23.6 MB, m18 15.9 MB, m22 1.7 MB, m12 2.5 GB (one blob of 1.4 GB). None missing. `stat` 0.2 to 0.7 s, read 0.5 to 4 s **on the hub, local disk**. **measured**
- Reading blobs is **not** the slow part for usual deltas. From a worker over NFS it was not measured; 2,000 small files with 8 at a time at 5 to 20 ms a round trip is 4 to 15 s. **inferred**

## 2. Can the worker get the list cheaply?

Yes.

- The daemon saves queue and cursors together: native writes one whole checkpoint atomically (`W/🔁️replica/⚙️engine/💽️persist/🦀️.rs:12-27`), TypeScript a checkpoint plus delta log (`W/🔁️replica/🟦️.ts:1538-1560`). The queue names each path's store entry: operation, sha256, size, executable, link target. **read**
- Events the state has not read: `readEventSpansV1` from the saved cursors, bounded by the positions of the request's cut (`W/📒️journal/🟦️.ts:691`), folded with `foldEventsV1` (`:824`). No function folds a cut from nothing cheaply; a whole fold (about 425,000 entries on a worker, journals of 258 MB on 23 December) is not needed. **read**
- Cost of the state on the hub (1,416,716 paths, 290 MB checkpoint, load 85): the daemon's own loader `loadLocal` took **68 s** and left 390 MB resident; reading only the needed columns took **6 s**, peak 200 MB. The stage reads only the columns. On a worker (about 425,000 files) 1 to 3 s and under 100 MB. Hub numbers **measured** (`gap-measure.ts`, `gap-measure-lean.ts`), worker numbers **inferred**. The stage's reader also builds the path index and two small tables; that whole reader was not timed on the hub.
- The fill is therefore faster than waiting. No stop.

## 3. A job without a stage

It runs in the replica itself. **Keep refusing as today.**

- A copy there costs a whole overlay build per job (clone of `🧰️framework`, `🌎️hub`, `.storybook`, links, dependency bindings), on machines whose limit is memory and disk. Not measured on a worker; a `cp -Rc` of a 644 MB framework copy plus two folders took more than 180 s on the loaded hub. **measured**, not representative
- The requester can always send a stage: `overlay.entries` needs at least one entry (`C/🧬️schema/🔣️.json`, `Overlay`), so the test file itself with `base` = `after` = its digest, gate `tests`. **read**

## 4. Limits

| Limit | Value | Why |
|---|---|---|
| files | 2,000 | covers m07, m08, m18, m22 today; m05 and m12 stay refused |
| seconds | 60 | plan plus apply; the overlay build is not counted |
| bytes | 512 MiB | m12 queues a 1.4 GB blob |
| journal events | 20,000 | bounds an origin the state has never read |
| parallel copies | 8 | |

## Conflicts, ignored files, dependency folders

- **Unsent edits on a waiting path** (or a path the daemon notes as kept): the copy gets the store's text. The stage's `base` digests are judged against the store's text, not the worker's disk.
- **Unsent edits on any other path stay in the copy, as on a synced worker today.** The copy is not compared file by file with the whole store; that would be a walk over every file (not built).
- **Ignored files** (`.gitignore` of the cut), local-only files, litter, `.git/` and the virtual index paths are not written.
- **Linked folders** (`.🧬semio`, `✏️s` when not staged): a link on the way to a waiting path is replaced in the copy by a real folder whose sub-folders are links and whose files are clones. Nothing is written through a link; every parent is checked with `realpath` before a write.
- `node_modules`, `.cache`, `.nx` are ignored paths. Installed dependencies stay the worker's; a changed lock file is written but nothing is installed (a synced worker has the same gap until it installs).
- **Partly copied top folders** (`🎓️teaching` and the like): only files already there, declared inputs and manifest names are written; an absent top folder stays absent.

## What a synced machine would hold back

The fill refuses (`held`) when an event of the tail is more than 60 s in the future, its origin is below the publish floor, retired or on probation. Not modelled: change sets split by the cut (all events up to the cut are applied), the delete breaker, the stale-put ring (`held-stale`) and the authority exclusions of the daemon. Those concern events a synced machine may keep back although the store has them. **read**

## Build

Stage: `~/.local/share/semio/worker-fills-the-gap-stage`.

- `C/👷️worker/🕳️gap/🟦️.ts` plan and apply; `📖️state/🟦️.ts` reader; `🧬️schema/🔣️.json` limits and EN/DE reasons; `🧪️tests/` fixture, Python model, 5 tests.
- `C/👷️worker/🟦️.ts`: port `gap`, used for requests with `overlay`; the result's `cut` is the cut the copy holds.

Flow for a staged job: plan (refuse cheaply, before any copy) → judge the `base` digests → build the overlay → write the waiting paths over it → run. A checkout without saved replica state (`unavailable`) behaves as before.

Changed behaviour to decide before landing: a staged job on a worker whose cut covers the request but whose fill fails (more than 2,000 waiting files, missing text) is now refused as `replica-behind`; today it runs.

Not wired: the remote-operation worker (`B/🌐️remote-execution/🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts`, `awaitCheckoutRevisionV1` for `overlay` and pins). Stage runs of landings go through the checkout test (`B/🚉️land/🛰️remote`, `B/🚉️land/🎭️stage-run/🛰️fleet`).

## For fast-landings (the requester)

Nothing new in the schema. The request must carry:

1. `cut`: the hub's cursors, `{origin: {segment, bytes}}` for **every** origin, as in `.cache/f/replica-cut.json`, taken **after** the stage's base digests were read from a tree that had written everything up to that cut (on the hub: queue empty). The cursors are read positions, so a requester with a queue names a state its own files do not have yet.
2. `overlay.entries[]`: per path `op`, `base` (digest at that cut, absent = must not exist), `after`.
3. `overlay.gate`: `{kind, paths}`.
4. A test without a stage, if it shall benefit: one `write` entry for the test file with `base` = `after` = its digest, gate `tests`, and its bytes as the input `checkout-test/overlay/<digest>`.

A refusal keeps `reason: "replica-behind"`; the message now says why (limit, missing text, cut, held, state).

## Test results

Run in scratch copies on the hub (`~/.local/share/semio/rce-logs/20261228/gap/`: `gl` = live, `gs` = live plus stage), one file at a time, `SEMIO_TEST_FILE_OFFLOAD=never`. No worker was used; no `repo stage test`, `repo test-file` or `worker-only.sh`. **measured**

- Stage's own file `C/👷️worker/🕳️gap/🧪️tests/🟦️.ts`: **5 pass, 0 fail**.
- The 28 test files below `C`, live and stage in pairs on the live text of 29 December 05:52: **150 pass, 4 fail, 1 unhandled error on both sides**, the same files with the same counts.
- Red on live and with the stage alike: `🧪️tests/🎯️target-platform` (1 fail and the unhandled error: the scratch copy has no `✏️s`), `🧪️tests/🏓️bounced-placement` (4 pass 1 fail), `🧪️tests/🔮️need-and-wait` (2 pass 1 fail), `🩺️cause` (7 pass 1 fail). The last three were not examined.
- No test of this folder is on either banned list.

Not run: any type check, any Cargo, anything on a worker, the fill against the real store or a native (Rust) replica state (the reader was timed on the hub's native checkpoint, with an empty queue), Windows and Linux (the linked-folder handling uses junctions there, untried), tests outside `C`.

The live file `C/👷️worker/🟦️.ts` changed during the work (sealed capture root for staged jobs). The stage was re-applied on that text; its base is `70e6b3b4c054…`.

## Open before landing

- Memory: every staged job on a worker reads the replica state (about 200 MB for a moment on the hub's 1.4 million paths, less on a worker). Memory is the most frequent reason workers refuse.
- The behaviour change named under "Build".
- The closed policy of the ledger and other schemas the native binary reads are not touched.

## Open: how a job learns cheaply that there is a queue (29 December, 07:30)

Proposal of fast-landings, not checked in the code:

- **A, small file:** the process that writes the replica's files keeps two numbers per origin in one local file: "read up to" and "written up to". It writes them BEFORE it publishes the cut. A job compares "written up to" with the request's cut and reads the big state (about 200 MB) only when it is behind.
  - The file names the process number and start time of its writer. A missing, old or foreign file means "unknown", so the big read, never "empty".
  - The job reads it again after its private copy is made, because files can be written during the copying.
- **B, cleaner:** the published cut itself says "written up to". Every reader is then right without a change. It touches the replica's code and the other readers of the cut, so change-sets has to decide.

Agreed with fast-landings: this stage is rebased on `test-copies-never-publish-stage` and lands after it; a queue that cannot be filled means a refusal; a green from a worker counts as proof only with a green on the hub. `worker-queues.py` records until 18:00 how often a worker has a queue.
