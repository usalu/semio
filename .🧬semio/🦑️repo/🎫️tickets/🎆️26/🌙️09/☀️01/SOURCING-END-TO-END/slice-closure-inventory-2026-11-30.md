# Closure-only inventory for slice reads (2026-11-30)

## Result in one paragraph
The premise "the slice read of a target scans the whole worktree file inventory for about 4 minutes before it reads the closure" does not hold on this checkout for the read that `repo run <project>:<target>` and `repo inputs` actually perform. That read is the selected-owner admission (`selection.kind==="tasks"`, `loadBuildGraphUnpinnedV1` with `baseline: true`): its file inventory is already the union of the files the closure's owners admitted (`files = admission.files`, `🕸️graph/📥️load/🟦️.ts` `inventory()`), hashed with the change-journal feed (`membership-hash` 0.09 to 2 s). The stage that the progress line calls "checking the file inventory of the tree" is the whole `inventory()` function, and nearly all of its time is `scoped-discovery`, the discovery of every owner of the closure (stat, open, read of their sources and 10^5 to 10^6 memo rows to verify). What did scan the whole tree was the other read path (the sealed generation: `loadGenerationGraphV1`, membership frontier in `🕰️host/🟦️.ts`), which is reached only by whole-workspace reads and by `SEMIO_BUILD_GRAPH_SLICE_READ=generation`. I built the closure-only inventory the request describes as a tested, tool-neutral module and measured it against the whole-tree inventory on this repo (4.8 s to 0.3 s cold, 0.1 s warm, equal result), but I did not wire it into the generation engine (reasons below), so the time to slice `os-hub:local-hub-owner` is unchanged by this ticket: it is dominated by owner discovery, not by an inventory.

## What I measured (this host, macOS, 10 cores, load 4 to 10, other agents building)

### A. Where a `repo run os-hub:local-hub-owner --dry-run` slice read spends its time (before; nothing of mine is in this path)
Closure: 1585 owners admitted (the plan counts 600 target nodes). The worker (queued 40 s at the gate this time) spent 12.3 min in `scoped-discovery` and never left the inventory stage; a peer then moved a host-capacity module (`replica not settled: Cannot find module .../🛡️warden/🔁️loop/🟦️.ts`, exit 75) and the read would have restarted from zero, so I stopped it (my PID only). No total time to slice exists for this closure on this host today. From the slice worker's own report (`$ROOT/.cache/f/slice-memory.json`, sampled every 4 s by `slice-inventory-poll.py`):

| inventory sub-phase | time |
|---|---|
| registry-check | 43 ms |
| memo-read (366 653 observations) | 1.66 s |
| memo-seed | 0.53 s |
| memo-check (admission memo, not reusable: new scope) | 3.1 s |
| scoped-discovery (owner admission) | 738 s when the read ended: 4089 owner checks, 1585 admitted, 997 503 memo rows verified |
| catalog + membership-hash (the file inventory proper) | never reached; 0.09 to 2.7 s in every earlier read (`[graph-phase]` summaries of the host logs: `workspace-membership-hash` 94 to 2182 ms) |

The queue for the host capacity gate came first: 134 to 270 s ("waiting for host capacity") in each of my attempts, before the worker started at all. That wait is what a user sees as "reading the project graph slice (270 s)" with no worker progress.

`sample(1)` of the running slice worker, summed over 19 samples of 4 s (`slice-inventory-sample.py`): `stat`/`lstat` 39 %, `open` 19 %, `getdirentries` (directory listing, the only inventory-like syscall) 10 %, `read` 7 %, `memmove` 8 % of the busy samples. Even a free directory inventory could save at most the 10 % of listing plus part of the stats.

The same selection with `repo inputs os-hub:local-hub-owner` (direct owner only, 1 owner; my run, the `[graph-phase]` summary the service logged right after it): inventory (`workspace-catalog-lookup`) 33.0 s of which `workspace-membership-hash` 0.09 s, `graph-original-inference` 11.5 s, serialize + expansion + publication 0.4 s. That run was then cancelled by the host warden (`bun-eval ... without a capacity grant`, exit 1, 361 s) after the graph was sealed.

### B. The primitive: whole-tree inventory against the closure-only inventory (real checkout, real closure)
`slice-inventory-bench.ts` (kept in this folder), closure = the 625 projects of the sealed selected graph of `@semio-tech/norm-din4108` (the largest recent closure on disk; the `os-hub` closure was not sealed yet), warm file cache, native run (the capacity gate kept the granted run queued for 13 min, so I ran it natively once, as the wave rules allow after 10 min):

| step | time | work |
|---|---|---|
| whole tree: `workspaceBuildFilesV1` walk | 2.1 s | 126 158 files, 34 613 members |
| whole tree: `buildGraphMembershipV1` (lstat of members and directories) | 2.7 s | |
| **whole total** | **4.8 s** | |
| closure only, cold (no previous) | 0.3 s | 7 954 directories listed, 6 173 members, 14 127 stats |
| closure only, stamps of the previous inventory (no feed) | 0.1 s | 0 directories listed, 625 areas stamped |
| closure only, change-feed proves every project quiet | 0.1 s | 0 directories listed, 625 stats (one per project root) |
| equality check against the whole scan | members equal, digest equal | `{"equal":true,"digest":true}` |

So on this host a warm whole-tree inventory is 5 s, not 4 minutes; the closure-only one is 16 to 48 times cheaper and gives the same members. (Cold file cache or a loaded host multiplies both, not the ratio.)

## What I built
New domain folder `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧭️slice-inventory/` (exported from the graph barrel `🕸️graph/🟦️.ts`):
- `🟦️.ts`: `readSliceInventoryV1(ports, {owners, closure, declared, previous})`. Areas are the roots of the closure's projects (the root project only its own direct files), plus declared paths (a file is stamped, a directory is walked below the repository's descent rules). Per project: change feed proves it quiet since `previous.cursor` (reused, no listing; one stat of the root as guard) or, without a usable feed, its own directory and member stamps decide (racy window honoured), or it is walked below its root only. The whole tree is walked only when the project set moved: registry rows differ (`sliceProjectSetV1`) or the feed names a project manifest that appeared or vanished anywhere. The answer is always the closure view (`inventory`), and with the whole scan also `whole` (an area for every project) so the next read is incremental. `sliceClosureV1` discovers the closure level by level from the sealed edges (only the fragments of the closure are read), `sliceReachableV1` makes a root below an excluded directory contribute nothing, exactly as a full scan does. Progress (`closure`, `walk`, `stamp`) and cancellation (`AbortSignal` between levels, directories and stats) are in every loop.
- `🔌️node/🟦️.ts`: `nodeSlicePortsV1(root, rules, onList)`, the file-system ports (also used by the measurement).
- `🧬️schema/🔣️.json`, `🧪️tests/🧫️fixtures/🔣️.json`: language-agnostic scenarios (tree, registry rows, closure, declared paths, steps with edits and the expected mode, walked, stamped and reused projects and members).
- `🧪️tests/🐍️.py`: independent model (`os.walk`, standard library) of the members of every step; `--check` equals the stored members, `--fill` writes them.
- `🧪️tests/🟦️.ts`: 12 tests.

## Ran
- `repo test-file` on `🧭️slice-inventory/🧪️tests/🟦️.ts`: **12 pass, 0 fail** (g1-m03, 13 s). They prove: the fixture obeys its schema; the Python model equals the stored members of all 16 steps; for each step the closure read equals the full scan restricted to the same areas (members and digest, `inventoryWholeV1`), equals the third-party `fdir` crawl restricted likewise, and lists only directories inside the walked areas (never `pkg/other`, never `docs`); quiet feed and valid stamps list 0 directories; an edit outside the closure costs nothing; an edit inside walks that project only; a registry that gained a project and a manifest that appeared are answered by the full scan (`mode: "full"`, reason `project-set` / `manifest`) and the next read is incremental again; the repository's real descent rules equal `fdir`; a refused feed falls back to stamps; cancellation before and in the middle of a read; progress never goes backwards; closure discovery level by level and unknown project; project-set digest.
- `repo typecheck` of the four files: no diagnostic in them. One diagnostic remains in a peer's file (`🧭️invocation/🛰️plan/🟦️.ts` line 140, `settled` not in the `requestPlanV1` type): not mine, not touched.
- Bench (B above): equal to the whole scan on the real tree.

## Why I did not wire it into the slice read
1. The default slice read does not need it (A): its membership is already closure scoped and journal fed.
2. The generation path that does scan the whole tree is entangled with the journal seam (`journalGraphSeamsV1`): `membership()` sets the `pending` state (digest, cursor, dirty index) that the fact classification and the build custody read afterwards, so a closure-only answer cannot simply replace it. A correct wiring is `host.membershipOf(previous, {roots})` used by `refresh` in `🕰️generations/🟨️.mjs` (the `membership(...)` call of the verification read with `only`), answering `{digest: previous digest, frontier: previous frontier, changes: closure changes, partial: true}` from `readSliceInventoryV1` with the areas derived from the sealed frontier (the sealed per-project stamps), and `hint`/`carried` skipped when `live.partial`, so a build still takes the whole membership. That change touches the engine every build uses and needs its own ticket and the generation test suites; I did not make it blind.

## Open items (the real hot spot)
- The cost is owner discovery of the closure, first read of a scope (journal attestation and owner vouches empty: `[graph-journal] memo-check reused:false skipped:0`, `[owner-vouch] open vouched:0`). Heavy owners (`workspace` 252 757 prior rows, `@semio-tech/framework-os-dev` 274 943, `repo` 76 510, `@semio-tech/dsl-derive-rs` 222 247) fail the child-process path ("the memory plan leaves no room for a child of 4096 MB") and run in the parent. Next steps with evidence: (1) a shared per-pass directory listing for `readBuildSourceInputMatchesV1` (`🔎️owner-discovery/🟨️.mjs`, its `walked` map is local to one owner call, so owners that glob the same big directories list them again); (2) journal vouching for the heavy owners' rows on the first read of a new scope; (3) let a new scope seed from a sibling scope's vouch records (the sibling seed exists for the admission memo only). The generation wiring above is the fourth item and only matters for whole-workspace reads.
- The 600-owner dry run ended without a total (peer edit, see A); a warm re-read of the same scope (journal attested, owners vouched) was therefore not measurable. The first full read of a new scope on this host takes more than 12 minutes in owner discovery.
- The capacity gate queue (134 to 361 s per attempt, behind other agents' 3 to 5.6 GB requests) is a larger share of the user's wait than any inventory; the warden also cancelled my first two attempts (`bun-eval ... runs without a capacity grant`, the pre-fix running warden), exit 1 after 304 and 361 s.

## Wasm needed
No (build tooling only).

---

# Follow-up (coordinator): wiring, in-flight reads under churn, owner discovery

## (2) The slice inventory is wired into the generation path (no dead code)
- `🕰️generations/🟨️.mjs` `refresh`: a verification read with an `only` scope now asks `membership(previous, signal, {roots})` with the roots of the closure's owners (`closureRootsV1`); a `live` answer marked `partial` never becomes a carried plan or a build hint (a build still takes the whole membership, so a published generation never gets a closure-only frontier or digest).
- `🏡️resident/🕰️graph-hooks/🔌️host/🟨️.mjs` (the journal seam): `membership`, `observe` and `epoch` forward the closure. The journal-fed path (dirty set, advance by dirty directories) is untouched and still answers first; only the fallback that used to stat or walk the whole frontier (`epoch`, governed) is cut to the closure. `full=false` (slice reads) was already known to the seam, so `factsVerified` never records a partial pass.
- `🕸️graph/🕰️host/🟦️.ts`: `membershipByStat(previous, signal, closure)` answers through `membershipOfClosure` = `sliceChangesOfFrontierV1` (new, `🧭️slice-inventory/🟦️.ts`): the areas of the closure are cut out of the sealed frontier (the sealed per-project stamps), proven by their own stamps or walked again below their root only, and the diff of those areas are the changes (`config` and `pending` flags as before). Digest and frontier stay the sealed ones. Progress/cancellation: the module's loops and the `signal`.
- Test (new, in `🧭️slice-inventory/🧪️tests/🟦️.ts`): the changes for roots `pkg/app`, `pkg/lib` and the root project equal the diff of a whole `walkFrontierV1` (the engine's own, independent walker) restricted to those areas after edits inside, outside and at the root; no directory outside the closure is listed; a quiet closure lists nothing. 13 of 13 pass (`repo test-file`, g1-m14). Generation suites after the change (`repo test-file`, 4 of the 5 files finished): graph-hooks 49 pass, generation journal 9, doubt 10, load 114, all 0 fail; the fifth file (`🕰️generations/🧪️tests/🟦️.ts`, the engine suite itself) did NOT run: its granted run sat in the capacity queue for more than 10 minutes and the native fallback crashed Bun inside a peer's half-edited `🌡️host-capacity/🎛️control/🟦️.ts`. It has to be run before this lands.

## (1b) An in-flight read is not ended by edits that happen to the implementation
Cause of the exit 75 I saw: the slice worker imports modules lazily while it reads (`🌡️host-capacity` gate, status, hand-over, upgrade, the warden loop, termination, ancestry, churn). The first lazy import after a peer moved or half-wrote one of them threw `Cannot find module`, `exitIfStaleImplementationV1` turned it into exit 75 and the service restarted the worker, however far the owner pass was. (Edits to files of the closure itself never did this: they go through the owner rounds, `evictOwnerFactsReferencingV1`, and re-derive only the owners that read them.)
Fix: `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️preload/🟨️.mjs` loads all eight modules before the worker leaves its boot step (`👷️worker.ts`); a module in the registry is served from it for the rest of the read, so the read completes against the implementation it started with.
Churn test (`🧱️preload/🧪️tests/🟦️.ts`, 3 pass, run natively because the capacity queue held the granted run for 9 min): (1) every relative `import("...")` found in the sources of the host capacity layer is in the preload list (so a new lazy import fails the test until it is preloaded); (2) a module loaded before its file is deleted and another rewritten half-way: the loaded one is still served, the never loaded one fails; (3) the worker preloads before `leaveBoot()`.

## (1a) Incremental owner discovery on a new scope: not done, with the reason
Measured: a new scope has an empty vouch ledger (`<scope>.vouched.json`) and an unusable admission memo, so each of the 1585 owners is probed by stat (997 503 rows in 738 s). The mechanism that would make it incremental exists per owner (`🪪️owner-vouch`: an owner stays vouched while the change feed reports nothing at, above or below its path rows) but its ledger is keyed by scope. Sharing it across scopes is unsafe as written: the vouch records the owner id only, and the same owner id can carry different row sets in two scopes (the selection's configuration reaches the owner's discovery), so a shared ledger would vouch rows that no read ever verified. The safe form is a ledger keyed by owner id plus a digest of the owner's row paths, recorded where the rows are at hand (`vouchedOwnerV1.hold`) and not at `outcome()`, which has no rows; that touches `observeOwnerFactsMemoizedV1` and the checkpoint format and can only be validated by full reads of 12 minutes or more on this host. I did not make it blind; it is the next ticket, and it is what removes the 738 s.

## Measurement before and after `repo run os-hub:local-hub-owner --dry-run`
- Before (this report, section A): worker 738 s in owner discovery, no total (stopped by `replica not settled`, exit 75).
- After: not obtainable today. The first attempt with `SEMIO_BUILD_GRAPH_SLICE_READ=generation` still ran the owner admission: the running graph service keeps the environment it was started with, so the switch never reached the worker (I did not restart the service). The second attempt (granted by `repo` itself) ended in 79 s with exit 75 on the client side before any graph read: a peer's half-finished edit of `🌡️host-capacity/📏️decision/🟦️.ts` (`Export named 'chargedHostMegabytesV1' not found`) made the command's own source snapshot restart 6 times. That is the client-side counterpart of (1b) (snapshot capture of the command's sources, not the worker) and is out of this change; it ends when the peer's edit settles.
- What the new code changes in the measured numbers: nothing in the owner pass (1a is open); the membership step of generation reads goes from a stat pass over the whole frontier (126 158 files, 34 613 members: 4.8 s here) to the closure (0.1 to 0.3 s for 625 projects).

## Open
- 1a as above.
- Run `repo run os-hub:local-hub-owner --dry-run` again once the peer's `decision` edit has settled, with the preload in place, to see whether a long owner pass now survives peers' edits; record the total.

---

# Follow-up 2 (coordinator): engine suite, shared owner ledger

## (a) Main engine suite
`repo test-file` on `🕰️generations/🧪️tests/🟦️.ts`: **37 pass, 0 fail** (g1-m14, 28 s), with the membership closure wiring in place. Together with journal 9, doubt 10, load 114 and graph-hooks 49 (earlier run) all five generation files are green.

## (b) Owner discovery: the vouch ledger is shared across scopes, safely
Change (owners vouched by row digest, one shared ledger):
- `🕸️graph/📥️load/🪪️owner-vouch/🟦️.ts`: `ownerRowsDigestV1(owner, rows)` = sha256 of the owner id and the sorted path rows (kind, path, fact). `vouchedOwnerV1.hold(rows)` asks and records under that id (`owner + rows`), `outcome(rows)` records under it too (it had no rows before, which is why a ledger could not be shared). An owner whose rows differ (another scope's selection reaches different files, or one file of it was edited) has another id and is probed in full; the others stay vouched.
- The ledger is `selected/owners.vouched.json`, keyed by the admission format only (`📥️load/🟦️.ts`), no longer `<scope>.vouched.json`; it is no longer cleared when a scope's memo is published (other scopes use it; the existing cap `maximumOwners` bounds it). Concurrent writers only ever lose entries, never gain wrong ones (each writes the entries of its own lineage cursor).
- Format bump, no compatibility: the ledger schema version is 2 (`🧬️schema/🔣️.json`), and opening the shared ledger deletes every older `*.vouched.json` of the directory. `observeOwnerFactsMemoizedV1`'s `outcome` now receives the rows (`memo`, `checkpoint`, `discovery`). The owner-facts memo and checkpoint need no change: they stay per scope and a new scope is seeded from sibling memos (`seedFromSiblingMemosV1`), the seeded owner then asks the shared ledger instead of probing every row.
- Language-agnostic scenario `🪪️owner-vouch/🧪️tests/🤝️shared-ledger/🔣️.json` (7 steps: first scope probes all, a second scope probes only owners the first never saw, an owner with other rows in a third scope is probed, an edit to one owner's file re-probes that owner alone in every scope holding it, an edit to an owner only one scope holds leaves the other scope untouched) with the independent Python model `🐍️.py`, and `🟦️.ts` (3 tests: probed owners of every step equal the scenario and the model; the digest moves with one owner's rows and ignores order; the old ledgers are dropped).
- `repo test-file`: shared-ledger 3 pass, owner-vouch 5 pass (the child script of its kill/restart test now passes the rows to `outcome`), repair-rounds 31, stale-facts 3, seal-under-churn 3, candidate 2; 0 fail anywhere.

## Live measurement
See the end of this section (written when the run ended).
**Live `repo run os-hub:local-hub-owner --dry-run` with the new code (host load 9 to 10, 12 requests queued at the capacity gate): not completed, stopped after 25 min by me.** The slice worker stayed in `scoped-discovery` (1912 owners checked, 603 456 memo rows verified after 1439 s, against 4089 owners after 738 s in the earlier run on a calmer host), so the two numbers are not comparable and I report no improvement from a live run. What the run did show: the shared ledger is live (`selected/owners.vouched.json`, version 2, 1961+ owners, the older per-scope ledgers gone) and a worker of another read that opened it started with 1573 owners vouched and finished with `memo 428, discovery 1, journal skipped 337 600 of 392 151 rows`; the first read of a cold scope still probes every owner once, which is the cost the ledger removes for every later scope and every re-read. A before/after on a quiet host remains to be taken: run the dry run twice, then `repo run os-hub:build --dry-run` (another scope over the same owners), and compare the `scoped-discovery` time of the second and third read with the 738 s.
