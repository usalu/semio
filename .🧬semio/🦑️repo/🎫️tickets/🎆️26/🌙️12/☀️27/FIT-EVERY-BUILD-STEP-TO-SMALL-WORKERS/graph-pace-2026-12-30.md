# 🐢️ Pace of the hub's fresh graph, 30 December 2026, about 21:07

Run `20261230T191625460Z-95295-bqhq6j` (`repo show projects`), started 20:16:25. Read from its `output.log`, the progress file of its claim and three 3-second `sample` looks. Nothing was started or touched. Times below are seconds since the start, taken from the `still working after N s` lines around each entry (30 s resolution).

## 1. Pace

The first project was counted at **2,298 s (20:54:43)**, not at 20:50: nothing before that produces a count.

| s | 2298 | 2388 | 2448 | 2538 | 2568 | 2688 | 2778 | 2898 | 2954 | 2991 |
|---|---|---|---|---|---|---|---|---|---|---|
| done of 6,063 | 0 | 14 | 26 | 62 | 64 | 69 | 99 | 99 | 106 | 122 |

- **Very uneven:** up to about 35 a minute in a burst, and two stretches of two minutes with 4 and 0.
- Mean since the first count: 10.6 a minute (122 in 693 s). Since 2,538 s: 8.2 a minute.
- **Rest at these rates: about 9 to 12 hours.** At the burst rate it would be about 3 hours. This is an extrapolation from 12 minutes; do not take it as a forecast.

## 2. Where the time goes

### Measured, the run as a whole

| Stretch | s | What |
|---|---|---|
| 0 – 421 | 421 | start-up: reading the build's own sources, checking the dependency generation (`generation-verify`, about 80 s by its own lines), verifying the tree once because the replica daemon is not healthy |
| 421 – 2,236 | **1,815** | `shared closures primed in 1815 s: 50 recipes, 48 derived, 2 loaded, 48 stale`, in one child, before anything else |
| 2,236 – 2,298 | ~60 | warm pass (0 warmed of 2,496), presence prefetch (36 s) |
| 2,298 – | | projects |

### Measured, the projects

- At 131 done: **130 fetched from the fleet, 1 inferred by this process**, 0 taken from the machine's own store.
- `owner records present: 2496 of 6063`, yet none is used. Of the logged first reasons (159 owners), 144 are `stamp inferrer:project-nodes … recorded e9dd893ea794, now 62e296645e91`: the records were made under another version of the inferrer. The rest are changed fields, sources, and paths into a dependency generation that is gone (`.cache/b/d/m/j/df12492a…`, 5 owners). The logged owners are a sample, not all 2,496.
- Waiting for the fleet: `5964 waiting for the fleet, which has not stored them yet`.
- This machine's own producer pool: 2 to 3 children, 0 to 1 owners running, **2.8 to 4.2 owners a minute**. Its stated limits: `the next one may start in 127 s`, `no idle core for the next child (0 of 10 cores idle, 5 booked by the machine's own work)`.
- The farm of this process: `9 workers fundable now`, then `asking the host for up to 1 worker processes`. The log does not say why it is 1.
- `the worker processes run at niceness 10` because the shell started the read as a background job.
- Fleet answers that failed: 11 looks faulted (7 unavailable, 4 transport); `graph-cache-breaker` `unreachable` once and `no-answer` several times.

### Looks at the processes

- Builder (pid 97026), 3 s: 1,879 of 2,129 main-thread samples wait in `kevent`. It waits.
- Judge (pid 59254), twice: almost all threads parked; some `access`, `stat`, `lstat`. About 27 % of one core over its life.

### Not recorded

No split per project into walking, reading, evaluating its script, booking, fleet wait and writing is printed while the run lasts. The code keeps an owner clock (`createOwnerClockV1`), but nothing in this log shows its rows. Whether `fetched from the fleet` includes what this machine's own pool produced is not recorded either.

## 3. What would cut the most

Paths under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/`.

1. **Do not hold everything for the shared closures.** `📦️project-nodes/🟨️.mjs:837` awaits the priming before the take and the inference start (lines 956-957); `🧭️script-inputs/🟨️.mjs:2204-2207` allows 4 at once, inside one child process. Run it beside the fetching of fleet records, as the warm pass runs beside the inference, and let an owner wait only for the closure it needs.
   **Saves up to 1,815 s per fresh graph whose closures are stale** (duration measured; saving inferred, at most that much). Not checked: whether adopting a fleet record itself needs those closures. Workers with stale closures pay it too (inferred).
2. **More producers for the owners.** The run is supply-bound: it computes almost nothing itself (1 worker asked of 9 fundable, `🏊️project-farm/🟨️.mjs:149-155`; pool children spaced and gated on idle cores, `📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs:138`), while the workers that should deliver are drained. Without a code change: start such a read in the foreground or through the graph server (niceness 0), and let workers that may take graph work take it.
   **Saving not known** (inferred to be the larger lever, since over 5,900 owners wait for supply). Why the farm is capped at 1 should be found out before changing it.

Not proposed: weakening the inferrer stamp. It is what keeps a record of another version out. But it means **every change that moves the `project-nodes` stamp makes all 6,063 records worthless on every machine** (inferred from the reason above), so such changes are worth landing together and not one at a time.

## 4. Addendum, about 21:11: why 1 worker, and what a fetched record needs

Read only (code, the run's log, and the names of a few variables in the builder's environment). Paths as above.

### Newer pace

235 of 6,063 at about 3,265 s (1 computed here, 234 fetched): 113 in 274 s, about 25 a minute. At that rate the rest takes about **4 hours**. It supersedes the 9 to 12 hours above only in so far as one more stretch is one more sample: the rate has moved between 0 and 35 a minute.

### Why the run asks for 1 worker

**It is the bound of a background read, on purpose. It is not a hub rule.**

1. This run is the graph server's background refresh. `🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/🔭️read/🟦️.ts:165` starts such a read with `SEMIO_HOST_CAPACITY_PRIORITY=batch` (and `SEMIO_GRAPH_BACKGROUND=1`, `SEMIO_LEASE_PRIORITY=background`). Seen in the environment of pid 97026, with `SEMIO_HOST_CAPACITY_PLAN` … `"fixedMegabytes":2858`.
2. `🏊️project-farm/🏊️pool/🟨️.mjs:29-33` (`backgroundGrantWorkersV1`): for `batch`, workers = `max(1, floor(workerMegabytes of the booking / 1536))`.
3. `🧠️memory/🟨️.mjs:87-101` (`graphMemoryAllocationV1`): of a booking R the parent takes half (`grantShare` 0.5), then the fixed block of 2,858 MB is taken from the other half, the rest is for workers. With R = 3,834 nothing is left, so the answer is the floor, 1. A second worker would need a booking of about 11.9 GB.
4. `🏊️pool/🟨️.mjs:106-110` takes the smallest of work (1,010), processors (9), memory (∞) and grant (1). `🏊️project-farm/🟨️.mjs:149-155` then asks for that.

The arithmetic in 3 is from the code; the live booking was taken from the log line `rebuild grant 3834 MB`. `SEMIO_GRAPH_WORKERS` is not set.

**A worker machine gets the same 1 for the same kind of read** (a background refresh with a booking of this size; inferred, no worker looked at). A read somebody asked for (`reason: request`) is not marked `batch` and is not bound by this. The producer pool that computes other machines' owners is another path (`🌐️owner-pool/🏃️runner`).

**Correction to section 2:** the niceness line's explanation ("a background job of the shell") is the message's generic text; this read is the graph server's refresh.

One worker also does the looks at fetched and stored records (`owner looks: 6063 owners in 5948 farm jobs … for 1 children`), so the bound slows the checking too, not only computing.

### Does a fetched record need the shared closures?

**No, by the code and the log.** A fleet record travels with bundles of the closure entries it names, which are imported into this machine's closure store (`🪪️graph-state/📦️project-records/🟦️.ts:25`). The log: `99 projects taken from the fleet with 460 closure entries, 0 of them did not hold here`.

Who does use them: an owner **inferred** here or in a farm child (it reads the primed entry; without priming it derives it on demand, `ensureClosureEntryV1`), and probably a **stored local record** whose references point at shared entries, at its look and in the warm pass.

**The priming holds back more than this machine.** The wave is announced to the fleet inside the take pass, which starts after the priming: in the log, `shared closures primed` (line 2154) comes before `6063 owners published to the fleet` (line 2170, about 2,268 s). So no worker was asked for any of these owners for the first half hour (inferred: no earlier publication line is in this log; another path to the fleet was not ruled out).

### Smallest change

In `📦️project-nodes/🟨️.mjs`, no new mechanism:

- line 837: do not `await` the priming; keep it as `const primed = (async () => { … })()`;
- line 957: `warm: () => primed.then(warmOwners)` and `infer: () => primed.then(() => Promise.race([stall, inferAll()]))`.

The take then starts at once: the wave is published about 30 minutes earlier and arriving records are used while the closures are derived. Inference starts when it does today.

**Saving:** up to 1,815 s on a fresh graph with stale closures (duration measured, saving inferred), more if the fleet's work is the limit, since it too starts earlier.

**What could go wrong**

- A look at a stored local record may derive a shared closure on demand while the priming child derives the same one: double work, or two writers of one entry. Not checked whether entry writes and imports are atomic against each other. A fetched bundle and the priming could meet the same way.
- The priming child and the farm worker then run at the same time: the memory of both has to fit the booking of a background read, which is why it has only 1 worker. This needs a measurement.
- A failed priming would surface after records were already adopted. It must still end the run as today (`primed` must keep a rejection handler and `infer` must await it).
- The stall watch must not count the wait for `primed` as no progress.

**Test that the graph stays the same** (next to `🧪️tests/🧰️shared-prime` and `📥️take/🧪️tests/🚀️release`):

1. One invented checkout with a few owners that share a tool closure, some records offered by an invented fleet. Read it once as today and once with the priming held on a gate that the test opens late.
2. Both reads must give byte-equal project nodes, and equal to the oracle's list of the files each shared closure expands to.
3. Order: the announcement to the fleet and the first adoption happen while the gate is closed; no local inference does.
4. A priming that fails ends the read with the same error in both.
5. Red on live: point 3.

## 5. The shared closures as a design, and the graph version (21:20 to 22:00)

### The inferrer version: confirmed

A stored record names the stamp of every inferrer. For `project-nodes` the stamp is **only the authored number** in `🔖️stamps/🧬️schema/🔣️.json` (`definitions.Protocol.const`); only `input-precision` and `package-managers` are also derived from a conformance corpus (`🔖️stamps/🟨️.mjs`, `🧮️conformance/🟨️.mjs:161-177`: declared stamp + hash of case outputs, schemas and import lists).

**Real example on this hub.** `semio-s-artifact-norm-en1993-mutations-protocol`: at `output.log` line 2918 its stored record was refused with `stamp inferrer:project-nodes … recorded e9dd893ea794, now 62e296645e91`; the two are sha256 of `…/project-nodes/1` and `…/2`. The file `inference/np/9bb99c06…json` now holds a `/2` record, written 21:06:59 from the fleet. The older one was overwritten, so the two versions of one project are not both on disk. The refusing comparison: `🏗️build/👁️observation/🟨️.mjs:1066` (`observationRowFreshV1`) with the current stamp from line 1213.
Of 2,599 stored records, **2,295 are still `/1` and 304 `/2`** (measured). `/2` came in commit `9351e548c80` (28 December).

Proposal for `stage-reach.py`: `…/SATURATE-WORK-FLEET-…/stage-reach-graph-version-proposal.py`, with `--test` (not run).

### The design

- The priming runs **beside** the take pass (`📦️project-nodes/🌱️prime-beside/🟨️.mjs`). The fleet is told and fetched records are used at once.
- **Only what computes here waits:** the owner loop (after its release) and the inference. The loop had to be gated too: it is started before the run of take beside inference, and the release alone would have opened it.
- A failed priming ends the take and reaches every waiter; a failed take stops the priming instead of waiting half an hour for it; a cancel reaches a priming that never answers.
- The stall watch counts the priming as movement.
- **Warm pass:** it waits, and is skipped when the take pass has already released the inference. Today it runs after the priming until the release. It only speeds up looks (`warmed 0 of 2496` in this run).
- **A look at a stored record** may now meet a missing entry. A look never derives one itself (`runClosureTakeV1`, `reask`: a walk child answers, or the look misses and the owner is computed later, after the priming). The graph is the same; some more may be computed.

**The same closure written twice: safe.** Entries, layers and values are written to `path.pid.random.tmp` and renamed (`🧭️script-inputs/💾️entries/🟨️.mjs:64-76`); layers and values are named by their content; a read checks the rows. The one file written in place is the small `travel` marker; a torn read of it is a miss.

**What a worker needs for a published project:** the registry digest, the command revision, the record identity and the session (contracts, command inputs, project roots, component roots, closure store path). All are made before the priming, and the publisher sends no closure entries (no `closure` or `prime` in it): a worker derives its own. Nothing existed only after the priming.

**Gain.** The priming took 1,815 s (about 20:23 to 20:54); **about 1,140 s of it, 63 %, fell in the time at priority 4** (20:30 to 20:48, and a minute at 20:49). Per fresh graph with stale closures: **about 11 to 30 minutes** (inferred: the lower figure is the part outside priority 4).

### The stage, `closures-are-derived-beside-the-take-stage`

**Landing:** it changes a tool file, so it **needs a window** (`landing-renews-tools.py` exit 1) and **restarts the cache service** (`restarts-services.py`). It does not move the inferrer version. `stage-reach.py` clean, no base moved.

**The finished-graph proof** is `🌱️prime-beside/🧪️tests/🏁️finished-graph`: the real producer (`createNodesV2`) reads an invented checkout of four projects (one needs another) against a real cache server; machine A publishes three, machine B takes them and computes the fourth, with the priming early, beside and held until the first acceptance (through the producer's own `onOwnerProgress`). Compared: the finished project nodes, and every record's value bytes, digest and result digest.

- Not compared: the records' observation blocks (they carry the file times of their own checkout) and the generation manifest file, which this path does not write.
- Parsed only, never run. What a first run may show wrong: whether a record's header digest is equal across two checkouts, the names under which computed owners are counted, and whether the private repository lets the run through under the light mirror.

### Would the running graph run notice this stage landing? (by reading, 21:29)

**It cannot be answered with a clean no.**

- **Its own code: no.** The run executes a captured implementation image (`…/⚡️cache/implementation/421345dbf…/….loader.js`), its farm workers and judges start from the same image, and a changed file on live is not loaded.
- **The claim on the graph: only if a second whole read is waiting.** The builder runs with `SEMIO_SEALED_DOOR_DIGEST`, so "current code" means the newest promoted door (`🕸️graph/🪪️read-identity/🟦️.ts:28-32`). A tool renewal moves it; then, if another claim is queued and this one is not nearly finished, the holder is deposed with `SEMIO_STALE_IMPLEMENTATION` (`🕰️generations/🔐️custody/🟨️.mjs:142-150, 109`): the command starts again under the new code, keeps its stored records and primes anew. At 21:29 only the holder's claim is filed.
- **The cache service restart:** fleet asks fail while it is down; the log shows the run going on over `graph-cache-breaker` `unreachable` and `no-answer` answers. Whether claims held in the service survive its restart was not traced.

So: land it when no second graph read is queued, or after the run.

## 6. Why the run almost stands, 21:35 to 21:40 (read and looked only)

- **The one farm worker (59254)** holds one job at a time (`slot.job`, `🏊️project-farm/🏊️pool/🟨️.mjs`), and 7 are queued (`children busy 1, idle 0, queued jobs 7`). At the sample its main thread waited for events; it used 7 s of processor in 30 s; no network socket, only pipes and a scratch file.
- **Walk child 41322** computes (walking files: `lstat`, `access`, 23 % of a core over its life). **41323** waits. **So the worker waits for its own child's computing, not for a file and not for the fleet.**
- Looks at fetched records are jobs of the same queue (`owner looks … for 1 children; the parent only dispatches and adopts`), so they wait behind long inferences. Log: `waiting for a farm child to look at the owner`.
- **Count:** 267 at 21:34:47, 278 at 21:35, 291 at 21:38: it creeps. Adopt-loop looks: 31 at 2,448 s, 367 at 4,789 s; 145 looks cancelled.
- **Arrived and unchecked: at most 1,044** (1,369 listed as stored, 283 adopted, 42 stale). An upper figure: `listed` counts names, and some were missed by an earlier look.
- **Are workers producing?** Cannot be told from the records here: neither record nor marker names a producer (the marker is this machine's own). The listed names grew from 28 to 1,369 in 39 minutes, about 34 a minute, against 3 to 6 a minute that this machine's own pool reports; that others produce is **inferred**. The shared store was not looked into.

**A restart keeps** the records (`.cache/b/g/m/inference/np`, 323 written since the start) and the closure entries (`.cache/b/g/m/inference/selections/8d8f21d7…/ce`, 1,426 entry files written since the start). The priming is short only if no file in those closures has changed since; not checked. **It loses** the 7 to 8 projects in flight (up to 28 minutes of work), the queue and the walk children's memory.

**Who waits:** nobody that this machine shows. The read is the graph server's background refresh (runner 95291); `serve-state.json` has `held: []`, `told: []`; only the holder's claim is filed; no other graph command is running. Its wanted projects are published to the fleet, so workers may be spending work for it.

**The smallest correction (own stage: the closures stage does not touch this file).** In `createFarmV1`, when a pool has one worker and it is busy, a queued **look** may start a second child that takes only looks, with a capacity request of its own, so no unbooked memory. Test beside the pool's tests, with an invented `spawnProcess`: one inference never answers, the queued looks are all answered; red on today's code. Not written yet. Open: what a look child needs in memory.

## 7. The stage `records-are-checked-while-one-project-computes-stage`

- **What:** when a farm has one worker and it computes, a queued check of a stored record books capacity of its own and starts a second child that takes only checks; it ends and returns the booking when none is left. A refused booking (asked again after `holdMilliseconds`) or a lost child leaves today's behaviour; the run does not fail (`🏊️project-farm/🏊️pool/🟨️.mjs`, `🟨️.mjs`, the policy value `checkerMegabytes`).
- **Memory, measured** (read only, writes refused by the kernel, nice 19): a process that loads the library and checks 300 stored `/2` records (419,775 rows) peaks at **1,067 MB footprint**, 1,418 MB resident, flat after 50 records. **It is a lower figure:** this program binds no closure store, so every record counted as moved at its first closure row, and the closure layers a real check reads were not loaded.
- **Booking:** 1,400 MB, the cap of one farm child (`farmChildFootprintMegabytes.project-farm.capMegabytes`, `🧠️memory/🪜️plan-stage/🧬️schema`); the policy value is set to that figure (nothing enforces the relation). What happens above it is described below.
- Tests: `🏊️project-farm/🧪️tests/🔍️checking-beside`.

### The second child's true peak, and what happens above 1,400 MB

- **In the run's log:** `graph: the second child that only checks stored records ended; it grew to N MB of the 1400 MB booked` (message `checked`, new in the stage). N is the largest of the sampled footprints and the sample after each check. The same request shows in this machine's published grant record (`origins/g1-server/grants.json`, `observedMegabytes`).
- **Above 1,400 MB** the pool ends that child at the next footprint sample (every second), returns the booking, puts the check back for the one worker and asks for no second child for `holdMilliseconds` (190 s). The run goes on as today. Without this the guard would not have acted before 2,380 MB (the largest cap class of a one-worker farm), so the stage carries its own limit; it is one of the test's cases.

## 8. A landing and the running background read (by reading, 21:53)

**The server gives way by itself, if the landing has to wait for the read.**

1. A landing whose files are in the import closure of the graph read is judged `busy` while a read holds the graph claim (`🚉️land/🚦️admission/🟦️.ts:40-55`, `landRunningReadsV1`, `landReadClosureV1`). Then `🚉️land/🧭️flow/🟦️.ts:191-194` writes `landing-ready/<pid>.json`.
2. The server following the read polls every 5 s (`🔭️read/🟦️.ts:294-296`, `🕸️graph/🟦️.ts:83`): a ready landing yields a **refresh** at once (`🚦️yield/🟦️.ts`, `refreshYieldV1`). It stops the read through its runner. A read somebody asked for does not yield.
3. While the announcement lives, no refresh starts (`refreshDeferred`). The landing withdraws it; then the server restarts its own code if due, and starts a new refresh at its next round with room.
4. **Which code:** a new read runs the promoted tools. If the promotion of the landed tools is not finished, it runs the **old** snapshot, as this run's first log line shows can happen. So look at that line of the new run.

**What does not end the old run:** a restart of the graph server (it adopts the running read without looking at its code, `adoptGraphReadV1`) and a restart of the cache service (the runner is detached; fleet asks fail for that moment). A landing judged `disjoint` also leaves it running. The stages change the pool and the producer, which the graph read imports, so `busy` is expected (inferred; the closure was not computed). After 15 minutes of waiting a landing goes through anyway (`maximum-wait`).

## 9. g1-m10, g1-m15, g1-m18 (their published records, 21:52)

Each runs only the pool's puller (138 to 162 MB) on this run's wave `c3909e68…` (11,968 units): **0 children, 0 claimed, 0 published** since the puller started (40, 74 and 68 minutes). Reason, in their own words: the next child needs 427, 609 or 964 MB and "only 0 MB are free above the 2048 MB floor". **So they spend no memory on computing this graph, and produce nothing for it.**

Across all pool records, only **g1-m02, m14, m17, m20 and m21** had published (15, 20, 32, 8 and 16), in pullers started about 5 minutes earlier. This corrects section 6: "others produce" holds for those, not for these three. This hub's own puller: 1 child, 0 published since its start 5 minutes earlier.

## 10. The checking child measured with closure data loaded (21:55 to 22:53)

Real stored records of the running graph (`.cache/b/g/m/inference/np`, `/2` only) against its closure store (`…/selections/8d8f21d7…/ce`), checked as a record check does (`projectRowsHoldV1`, then `resolveClosureRefsV1`), read only, writes refused by the kernel, nice 19.

| Run | Records | Closure entries loaded | Peak footprint |
|---|---|---|---|
| keeping everything | 5 | 30 (5 stale) | **1,339 MB** (sampled; run stopped) |
| releasing after every record | 10 | 54 (9 stale) | **1,185 MB** (sampled; ended by the 20 minute bound), 675 to 900 MB between |

- Above 1,250 MB without releasing, so the child now **works in portions of one check**: after each check it drops the shared closure and source state and everything retained (`releaseCheckedV1`, `👷️service`, asked by the worker for a job the pool marked `checker`). The cap stays 1,400 MB.
- **Margin and limits:** 65 MB under 1,250; only 10 records, because one check takes about two minutes on this loaded machine at nice 19. The stage releases a little more than the measured run did (it also shrinks the bounded caches). A child that still passes 1,400 MB is ended and the run goes on (section 7).

### Tests, 22:00 to 22:53

- `records-are-checked-while-one-project-computes`: red on live (the three new cases fail), green on the stage **before** the portion change (`OFFICIAL yes`, 6 files); rerun queued after it.
- `closures-are-derived-beside-the-take`: its behaviour test passes (8 of 8), as do `release`, `read-parent`, `parent-budget`. **Not run:** `finished-graph`, `bytes` and `shared-prime` cannot run in the light copy (`No-follow authorizer DATA directory required`: the private repository cannot be set up there); they need the hub slot. `set-aside` (1) and `look-job` (2) fail on the stage and, with the same counts, on live's text.
- `would-promote.py` for the closures stage: promotable, exit 0.

## 11. Three checks while the rerun waits (22:55)

**The look-lane's `OFFICIAL yes` was before the release change.** It covers the stage without `releaseCheckedV1`, without the `checker` mark and without the new fixture. The stage as it is now has not passed any run yet; its rerun is queued.

**`set-aside` and `look-job`: same cases, same errors.** The three failing cases have the same names, matchers and expected values on live and on the stage; the received texts differ only by the stage's own insertions. Because a failing test stops at its first assertion, all 22 assertions of the three cases were also evaluated on both producer texts: each gives the same answer on both. Three are false on both: `lookQueue.ask(name,withdraw)` is absent, and so are `…lookProject(job,takeAway,signal)…` and `ownerStopBelongsToScopeV1(error,scope)`. Nothing was repaired and nothing newly broken.

**The 10 measured records were among the small ones.** Sized from disk (uncompressed text of the closure entries, layers and values a record names, plus its own rows), 637 `/2` records, median 0.4 MB:

| Record | Total | Closures named (absent from the store) |
|---|---|---|
| `@semio-tech/framework-rs` (largest) | **47.3 MB** | 220 (125) |
| `@semio-tech/print` | 8.8 MB | 366 (253), 23,197 rows |
| `@semio-tech/os-plugin-describe-rs` | 2.1 MB | 47 (27) |
| largest of the 10 measured | **0.8 MB** | 15 (9) |

None of the three largest was measured: the largest is about **60 times** the largest of the 10. So 1,185 MB says nothing about the large records, and the 65 MB of margin is not established. These are text sizes, not memory; how much memory they cost was not measured, and the many absent entries may mean this count misses some. A child that passes 1,400 MB is ended and the run goes on (section 7). A longer measurement should start with these three, when the load is below 20 (it is 47 to 61 now).

## 12. Two equal plan requests with their own grants (by reading, 23:15; no code)

Paths under `🏗️build/🏡️resident/`.

**Cost of the second computation: not established.** The hub's host logs print no plan durations and its published records hold none; measuring needs a service in a scratch checkout, not started (load 63).

**By the code it is narrower than stated.** The service starts two jobs (`🏛️service/🌐️host/🟨️.mjs:92` keys on `grant` and `owner`; join at 419-421). Below it the slice pool already joins loads **that name a selection of tasks** across grants: they are matched on `baseOf` (`🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs:466`), which has no grant, and a load joined from two grants drops its grant (line 483). Only loads **without** a selection are matched on `shareKeyV1` (line 41), which has it. So the doubled slice work is that of whole-graph questions, plus whatever each job does outside the pool.

**Why the grant is in the key.** The job hands `frame.grant` and `frame.owner` to the planner (`host/🟨️.mjs:498`). The worker's booking is nested in the caller's grant (`parentGrant`, slice pool line 293), so a caller that already holds memory does not queue behind itself, and its leases run under the caller's owner (line 56).

**What must hold if the starter is cancelled while a second caller waits**

1. The computation goes on; it ends only with the last caller. This holds today for joined callers (`attach`).
2. Nothing running stays booked under, or leased to, a caller that is gone. Either the load is re-booked under a waiting caller's grant and owner, or it is stopped and started again for that caller; what it wrote to disk is reused.
3. A failure that comes from the starter's grant (its cap, "unfundable") is not handed to the second caller; it is asked again under its own grant.
4. No deadlock: a job that still waits for memory may be admitted on the grant of **any** of its waiting callers, or two callers that hold memory can wait for each other's release.

**Smallest change, if the cost turns out to matter:** take `grant` and `owner` out of `jobKeyV1`; a job remembers its callers' frames; when the caller whose grant it runs on leaves and others remain, it restarts for the next one (point 2), and a grant-caused failure does the same (point 3). Nothing else moves.

**Tests** (invented planner and grants, beside `🧪️tests` of the host): two equal frames with two grants give one job and two answers (red today); the starter cancelled, the second answered and the planner called again under the second grant; both cancelled, the job abandoned once; a cap failure of the first grant is not seen by the second; different targets stay two jobs; a job waiting for memory is admitted on the second caller's grant.

## 13. The look-lane after the release change, and the tests the pair touches (23:20)

- **The rerun is in:** `records-are-checked-while-one-project-computes-stage` as it is now is `OFFICIAL yes` (6 files); its three new cases are red on live. This replaces the first statement of section 11.
- **`touched-tests.py`:** the closures stage touches **71** tests, 5 counted as run (66 not); the look-lane stage touches **43**, 6 run (37 not). The missing test files are listed in `🗑️generated/graph-pair/touched-missing-{closures,records}.txt` and go into the next light run of each stage, with `finished-graph`, `bytes` and `shared-prime`. **Until then neither stage's tests are complete.**

## Landing order of the stages from this page (31 December)

`a-foreign-owner-stop-first` lands first. Then `closures-are-derived-beside-the-take` and `the-plan-limit-asks-the-given-host` are rebased onto it (only `📦️project-nodes/🟨️.mjs`), once it is live. `records-are-checked-while-one-project-computes` comes after them, if it holds the same file.
