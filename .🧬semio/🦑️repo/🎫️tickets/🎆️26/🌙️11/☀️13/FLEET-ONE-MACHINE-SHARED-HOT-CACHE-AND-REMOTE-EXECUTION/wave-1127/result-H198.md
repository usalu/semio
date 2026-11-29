ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H198/stage-owners (gate check pending (train)); second stage /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H198/stage-m04 (gate check pending (train)). Land order: any, the two stages share no file. Finding 2 has no stage (see its section). Written 02:50 on 11/29.

# H198 result: three live health findings (m04 tools stage, graph image 95 %, pid 50389 `show`)

Evidence below is read-only: fleet store `/Users/Shared/semio-store/v1/origins/<origin>/`, `repo fleet status --json`, `repo leases status`, `repo cache status --json`, `.cache/f/graph-server/*`, `.cache/b/g/m` (du, age census), `ps`. No `repo fleet run` exists in this repo (`repo fleet` has only `status|hostname|broken`), so nothing was run on a worker except the staged proofs. Nothing live was edited or deleted. The only process I stopped is my own `repo cache gc --dry-run` (pid 64493, after 31 min with no output on the loaded coordinator).

## 1. g1-m04 tools stage fails on every attempt (attempt 19)

Decisive lines (`/Users/Shared/semio-store/v1/origins/g1-m04/ready-log-tools-failed.txt`, same in `ready.json` tail):

```
Not enough storage to publish the publication of the nx SDK: it needs 1610612736 bytes, the declared ceiling is 1485824000 bytes and 1485824000 bytes are free on the tool store. Free disk space or reduce the SDK; nothing was written
repository:command failed with exit code 1
[tools:setup-refusal] {"id":"rustup","phase":"verify","status":"differs","pin":"1.29.0","found":"1.29.2","location":"/home/deck/.cargo/bin/rustup","primary":null}
```

(the rustup line is the second, independent failure, see below.) The host is fine: 30.8 GB free of 475 GB, 941k inodes free (disk facts line of the same log), so this is not the host disk, it is the size of the `tools` image.

Cause chain (code read):
- `prepareManagedToolingStorageV1` (`⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🟦️.ts` line 84) demands `minimumAvailableBytes` free in the tools image. On the cold path (no sealed SDK index yet) the demand is the schema constant `minimumInstallerAvailableBytes` = 1610612736 (1.5 GiB). It first retires every quiescent generation, measures again, and if still below throws `sdk.derivative-capacity`. The message prints `ceiling` and `free` both as the second measurement (`left`), so "ceiling 1485824000" is the free space of the image after retirement, not a policy ceiling.
- After retiring everything the tools image on m04 has 1485824000 bytes (1.38 GiB) free: it holds 61 MB of native tools (partitions.json) and about 119 MiB is file-system overhead, i.e. the image is a 1.5 GiB image. It can never satisfy a 1.5 GiB (let alone the up to 2 GiB `maximumHeadroomBytes`) demand: the stage is unsatisfiable by construction, not stuck behind a holder.
- Why a 1.5 GiB tools image: `tools` is a fixed (non-elastic) partition declared 8 GiB with `hostSharePercent: 10` and no `needBytes` (`📦️budget/🔣️policy.json`). A new fixed image is cut to 10 % of the host free bytes at birth (`hostShareCapacityV1`), and an existing image keeps its receipt size (`pinnedCapacityV1`: "a changed declaration takes effect only through the explicit reset"). m04's host had about 15 GB free when the image was born (the dependencies stage log of 11/27 01:14 shows 13 GB free, 11/25 129 GB), so the image got about 1.5 GiB. Every Mac of the fleet has 8 GiB (coordinator `image.json`: size 8588926976).
- Not proven directly: the exact size of `/home/deck/semio/.cache/b/t/image.json` on m04 (no verb runs a command on a worker, the cache dir is not replicated). Derived from the numbers above; the free-after-retirement figure alone proves "below 1.5 GiB even when empty".
- Second, independent failure (machine state): rustup is 1.29.2 on m04, pinned 1.29.0. `tools setup` treats rustup as bootstrap-owned (`setup.kind: bootstrap`), logs "installed by the bootstrap script, not by this command; run the bootstrap again" and returns a non-ok report, so the stage would still end non-ok after the storage is fixed. rustup self-update on the Linux box moved it. Needs the bootstrap script on that machine (or a pin update to 1.29.2), neither done here.
- Earlier causes from audit A10 (stale lease holder 1607791, 27 h) are gone: the registry in `ready-log-tools-containment.txt` now lists one not-ours entry started 00:05Z on `.cache/b/c`, no queue on `t`.

Machine or code: both. Code gap = a fixed image can be born smaller than its own writers' demand and nothing recreates it. Machine = m04's already born image and the rustup version.

What I did: nothing on m04 (no fleet verb to run a command there; recreating the tools image is destructive and needs the machine's own `repo` run, and rustup needs the bootstrap script, which downloads). Staged the code fix.

Staged: `SP/H198/stage-m04` (policy `partitions.tools.needBytes` 6 GiB on every platform + test with independent Python model). Effect: every NEW tools image is born at least 6 GiB (above installer 1.5 GiB + max derivative headroom 2 GiB). It does not enlarge m04's existing image: that needs the explicit image reset on m04, or an automatic "born smaller than need" recreation for fixed partitions, which does not exist and is left (see "left").

## 2. Coordinator image `graph` 95 % full

Numbers (`repo fleet status --json`, `.cache/b/g/m`, du at 01:54-01:58): image `fixed.dmg` 34358730752 (the elastic maximum), APFS used 32.8 GB. Per directory (du -sk, `.cache/b/g/m`):

| directory | size | owner | declared ledger area / budget |
|---|---|---|---|
| generations/j (28 625 fragment `.json.br`) | 19.5 GiB | repository:graph-store | none |
| generations/o (523 886 `.rows.br`) | 3.6 GiB | repository:graph-store | none |
| generations/members.jsonl | 0.58 GiB | graph | none |
| inference | 4.7 GiB | graph | graph-inference 2 GiB |
| derived-nodes | 0.8 GiB | graph | graph-derived-nodes 0.5 GiB |
| build-input-closures (38 849 entries) | 0.26 GiB | graph | graph-closures 1.25 GiB |
| selected, part-ids, rest | 0.4 GiB | graph | |

Age of `generations/j`: 12 844 files / 8.6 GiB older than 48 h, 9 767 / 6.65 GiB 24-48 h, 2 549 / 1.8 GiB 12-24 h, the last 12 h 3 465 files / 2.5 GiB. `o`: 408 219 files older than 48 h (2.8 GiB).

Why the guard and `repo cache gc` did not collect:
1. `generations` (75 % of the image) is not a declared ledger area (`💾️storage/🧾️ledger/🔣️policy.json` has graph-inference, -closures, -derived-nodes, -stat-index, -lock-closures only). `repo cache status --json` shows the graph partition `state: evict`, `excessBytes/evictBytes 5541362074` against `contentLimitBytes 27487790694`, but the five declared graph areas are all `usedBytes: null, over: false` (not measured), so there is nothing to select.
2. The only collector of `generations` is `retire()` in `🏗️build/🕸️graph/🕰️generations/🟨️.mjs` (line 578), and it is called only at the end of a successful build, after `publish`, and only when the claim is alone (line 439). The graph has not published since 11/20: `generations/current.json` = generation 260, `manifest: null`, `reason: "closure-missing"`; `repo fleet status` says "Generation: none published". Every refresh of generation 261 (`graph: refreshing 5093 projects (generation 261)`) was killed before publishing (see finding 3), so `retire` never ran for 9 days and the fragments of all attempts piled up. The one manifest left (`generations/m/a09127...json`, 6.3 MB) names at most about 5100 fragments; 28 625 are on disk.
3. The live builder (pid 50554, token cfea7b0e...) holds exclusive `graph-custody:.../generations` and the fragments of the run in progress are not named by any manifest yet, so while it lives nothing under `generations` is provably dead by the tool's own rules. I did not delete anything by hand.

What I ran: `repo cache status --json` (read), `repo cache gc --dry-run --area=graph-inference,graph-derived-nodes,graph-closures,graph-lock-closures` (see "gc dry-run" below). No collection executed.

gc dry-run: `repo cache gc --dry-run --area=graph-inference,graph-derived-nodes,graph-closures,graph-lock-closures` printed nothing in 31 min (it sat in `source.served` behind the coordinator load) and was stopped by me with SIGTERM ("Cancelled (SIGTERM); leases released"). So nothing is collected and nothing was verified as collectible. Over-budget areas by du: graph-inference 4.7 GiB vs 2 GiB, graph-derived-nodes 0.8 vs 0.5 GiB (about 3 GiB reclaimable by the ledger's own gc once a live builder does not hold them); that is 9 % of the image, not the 5.5 GB the ledger asks to evict, and the rest sits in the undeclared `generations`.

Staged: nothing for the collector. A correct fix needs a design decision I cannot prove on a worker in this window: (a) declare `graph-generations` as a ledger area whose unit is one fragment/rows file named by no retained manifest and no live custody claim (never one of the five top-level directories), measured by the ledger, and (b) run the orphan sweep of `retire` also at the start of a build, under `claim.alone`, with the grace window, instead of only after a publish. Left for a lane with a worker overlay.

Left for finding 2 (needs a decision, not a deletion): (1) let the guard see `generations`: declare it with a measured size; (2) run the orphan sweep also at build start under `claim.alone`; (3) once a read can finish (finding 3), the next publish runs `retire` and frees the fragments of the dead attempts (about 15 GiB by the manifest count above). Nothing in `generations` was touched by hand; do not delete it while pid 50554 holds the custody.

## 3. Run pid 50389 `show` (phase owners 420/5465, ETA ~60000 s)

Who and what for (evidence):
- `ps`: pid 50389 `bun .../🏗️build/🚪️door/📜️script.ts repo show projects`, started 00:08:11, cwd the checkout, parent 50381 (ppid 1) = `.../remote-execution/🛰️sidecar/🕸️graph/🏃️runner/🟦️.ts .cache/f/graph-server/read-record.json read.log read-watch 1800000 2000 /Users/ueli/Documents/semio refresh /Users/ueli/.local/bin/repo show projects`. Environment of the child: `SEMIO_FLEET_SIDECAR=build-agent`, `SEMIO_FLEET_ORIGIN=g1-server`, `SEMIO_BUILD_GRAPH_POLICY=fresh`. `read-record.json`: `"reason":"refresh","runner":50381,"read":50389`.
- So it is the fleet's own graph sidecar on the coordinator (role graph of the build-agent), not another agent's command. `read.log` line 20: "no machine holds a complete generation of the whole workspace and none is reading it: this machine reads it once and offers it to the fleet". Purpose: build and publish generation 261 of 5093 projects.
- Holds (`repo leases status`): exclusive `graph-custody:.../generations:cfea7b0e...` (no waiter now, queue 0), shared `repository-graph-facts:...:shard:7`, shared fixed images o/d/g, memory grant 3072 MB reserved against 5988-6983 MB used (the child 50554 has RSS 5.7 GB). Priority background, not holding the Bazel/Nx builder slot ("graph 0 waiting, builder -"). What it blocks: any second graph writer (custody), and it makes the machine admission over-commit by 3-4 GB (spare 945-2250 MB above the floor).

Why 16 hours: the number is an artifact, the real read is about 2-3 h, but it never completes.
- `leases status` itself says "inference: 50 of 50 · about 1 min left"; `read.log` waves count `done 16607 of 21286` (78 %). The "owners 420/5465" shown by fleet status is the custody side file `generations/s/<token>.progress.json` (`{"phase":"owners","done":420,"total":5096}` and its `advancedMs` moves whenever the phase label changes), and `leaseEtaV1` extrapolates linearly from the phase start: `phaseElapsed / done * (total - done)`. A counter that advances in bursts (420 owners after ~5000 s) extrapolates to days. That is the defect staged below.
- The rate: 357 + 48 + 175 + 50 projects in waves in 6100 s; one project, `@semio-tech/framework-os-dev`, held the single inference thread for about 1700 s (`graph: @semio-tech/framework-os-dev has run 1728 s with 0 rows and is parked: resolving closure references in the parent`), and the process runs 5.5 GB against a 3072 MB grant, so the footprint gate drops to "inferring one project at a time" (`headroom of -1322 MB is below one project`), the project farm shows `"farm":{"workers":0}` in every wave.
- Why it never finishes: the five earlier reads of this generation (`read.1795872702695.log` 8241 s, `...882567811` 9561 s, `...894588027` 11721 s, `...906421559` 10258 s, `...906856148` 230 s) all end in "Cancelled (SIGTERM)", "Process X received SIGKILL from owned execution repository:command", at 68-81 % of their wave counters (for example `graph-wave done 20897 of 25752` shortly before the 11/29 00:00 cancel). The door-board asks a holder to hand over when its code digest differs from the library (`stale-code`) or it does not advance for 600 s (`stalled`; the 1700 s closure derivation does not advance `done` or the phase), `🕰️generations/🪧️door-board/🟨️.mjs askReasonV1`. Each landing changes the library digest, so a 2-3 h read cannot outlive the landing train. pid 50389 is already marked `freshness: older` (digest db35cb6176b5 not newest) and will be asked at the next waiter. Not proven which waiter killed each read; the log shows the SIGTERM sender is another `repository:command`.

Staged: `SP/H198/stage-owners` = `leaseEtaV1` credibility bound: a counter-based estimate is used only when it ends within `overdueFactor` x the median of earlier holds of the same kind (else the history estimate, else overdue/no number), three new fixture rows, Python oracle updated.

READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H198/stage-owners
Files: `🧰️framework/🔨️modules/🏃️process/🔒️leases/📈️standing/⏱️eta/🟦️.ts`, `.../🧪️tests/🧫️fixtures/🔣️.json` (3 new etaCases rows), `.../🧪️tests/🐍️model.py` (independent oracle, same rule).
Proof on a worker (production test-file remote port, overlay `T/🧰️scripts/H198/proof`, deleted): `🧪️tests/🟦️.ts` ran on g1-m15: status passed, 26 pass, 0 fail (includes "holder states and ETAs match the corpus and the model" with the new rows against the TS implementation and the Python model). Negative control: the same overlay with the LIVE (old) `⏱️eta/🟦️.ts` ran on g1-m07: 25 pass, 1 fail, the failing test is "holder states and ETAs match the corpus and the model" on row `bursty-counter-beyond-history-uses-history` (progress extrapolation 60059 s instead of the history answer 1000 s). Never ran: typecheck, the `repo land check` gates, the status/fleet-status suites (they take `etaMinutes` as input; no test reads the three new rows).

READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H198/stage-m04
Files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json` (`partitions.tools.needBytes` 6 GiB darwin/linux/win32), `.../🧪️tests/🟦️.ts` (one appended test with a Python oracle, docstring starting with an emoji). Do NOT land this before understanding the left item: it only affects images born after it lands.
Proof on a worker (overlay `T/🧰️scripts/H198/proof-m04`, deleted): `budget/🧪️tests/🟦️.ts` ran on g1-m07: staged files 24 pass / 3 fail, baseline (the unchanged live policy and test through the identical overlay) 23 pass / 3 fail. The same three tests fail in both ("the nx partition provisions its own backing...", "the declared dependencies need leaves the store its install...", one unnamed): overlay artifacts (relative `new URL`/`import()` paths in the test that my rewrite did not fix, "Actual Native platform image required"). The new test "the tools image is never born smaller than the Nx installer demands..." passes (the +1). Not run: negative control for this test (without `needBytes` the test cannot even read the table), typecheck, `repo land check`, and the real ledger/budget path on a Linux host. Also not looked at: whether a 6 GiB need makes `requireImageFitsHostV1` refuse small Windows or Linux hosts (host free below 6 GiB when the image is first born).

## 4. Memory `danger` on seven workers at workspace 5/5 (no action)

g1-m02 `memory.json` (01:58): level danger, hold true, 11.6 GB in 15 subjects of 16 GB: a `slice-pool/worker.ts` (3.5 GB RSS, 929 s CPU, age 2015 s) reading the project graph slice ("Reading the project graph slice (2024 s): reading the owners (round 2) 308 of 3600"), 6 cargo processes 3.3 GB, 5 local units 3.6 GB. Every worker re-infers its graph slice after a landing because no complete generation is published (finding 3), so one landing makes all workers hold a 3.5 GB slice-worker at once: yes, space landings (or wait for a published generation) until finding 3 is fixed.


## Left, in order of value
1. Finding 3 root: a 2-3 h graph refresh is cancelled by `stale-code` (every landing changes the library digest) or `stalled` (600 s without an advance, the 1700 s closure derivation of `@semio-tech/framework-os-dev` advances nothing) before it publishes; no generation since 11/20 (`current.json` 260, manifest null, closure-missing). Every worker then re-infers its own slice (finding 4) and the image fills (finding 2). The fix is in `🕰️generations/🪧️door-board` (a holder that heartbeats unit progress, or finishes the publication before handing over for `stale-code`) plus giving `show`/`graph` a grant that fits a 5093-project read (`🔣️policy.json` operations `show`/`graph` fixed 3072 MB vs 5.5-7 GB used; the owner-pool child hard minimum is also 3072). Not staged: no worker proof possible in this window (no idle machine 02:05-02:45), and it changes cancellation semantics.
2. m04 itself: rebirth of its 1.5 GiB tools image (explicit image reset on that host) and the bootstrap script for rustup 1.29.0 (or pin 1.29.2). Nothing can be run on a worker with the fleet verbs available here.
3. Proof availability: all 14 workers were at workspace 5/5 (calm to danger); the offload port answered `no-idle-machine`, `queue-timeout` or `infrastructure` about 70 times in 45 minutes before the first row ran. Landings are the cause (findings 3 and 4), so proofs and landings compete.
