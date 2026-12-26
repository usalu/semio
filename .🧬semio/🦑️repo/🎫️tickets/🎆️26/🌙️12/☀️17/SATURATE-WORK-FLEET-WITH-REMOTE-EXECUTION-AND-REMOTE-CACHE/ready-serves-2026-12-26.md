# 🚦️ Ready serves: why four workers take no operations (26 December 2026, 05:30 to 06:10 CET)

Read only: store records, `why-not-ready`, mesh `status` and `listing`. Nothing on any machine was changed.

## Causes

### g1-m14: two separate faults

**Readiness** (`waiting`, stage `dependencies`, 160 attempts): deadlock in the loop.

- `dependencies` is stale, so the loop starts it. `launchProof` asks `readyLaunchPredecessorsV1`, which demands a current completion of every earlier stage except passable held ones. `native` is held, not passable, and never completed for the present digest (no `ok` in `ready-timings.json`; last failure 22 December 10:12). The proof is `undefined`, the launch is deferred, and it is tried again.
- While `native` is held it can never become defined. `dependencies` does not need `native`: `DegradedPolicy.stages.native.skips` is `repo-mcp, tools, workspace`.
- Since: at latest the last native failure, 22 December. The first deferred launch is not in any record.

**No execution worker** (`worker-registration-missing`): the `dependencies` cache image is not attached.

- `sidecars.json`, build-agent, every 15 s: `joining … without a worker: the cache partition of the worker home is not attached yet … "partition":"dependencies","id":"remote-…`.
- The worker home `remote-execution-worker` is a nested area of that partition (`⚡️caching/💾️storage/🧾️ledger/🔣️policy.json`). The disk facts of 04:39 list the images `l`, `o`, `p` and no `d`.
- The same image holds the packages: the pool reports that no TypeScript compiler exists.
- What would attach it is stage `dependencies`, which the deadlock keeps from starting. The agent itself never attaches it (only the cache role attaches its own `products` image).
- Since: at latest the boot about 19:34 on 25 December (uptime). Whether m14 had a worker before that boot is unknown.
- Also open, not examined: `serving.json` is unchanged since 24 December 09:14 (`promotion-failed`, 6 attempts). The scheduler may still refuse m14 for that after both faults are fixed.

### g1-m20: the same deadlock

- `waiting`, `dependencies`, 3045 attempts, `readyMs: null` (never ready). Tail: `waits for a current launch proof`. The sidecar logs `stage dependencies starts` every 35 s.
- Predecessor without a proof: `native` (last failure 22 December 07:35, no adoptable green generation). `repo-mcp` is behind it too.
- It has an execution worker and serves its sealed code.
- `dependencies` passed once, 21 December 23:23. Its digest is stale now; which input changed is not readable (`state.json` is protected).

### Why m16 and m18 are ready although they showed the same text

- **m18**: record `ready`, `stage: null`: every stage is current or blocked, so its recorded `dependencies` digest matches again and no launch is needed. Why it matches again (files back to the old content, or `readyLockHeldDigestV1` holding it) is not proven. No `dependencies` run is in its timings.
- **m16**: `stage: dependencies`, `reason: refreshing`. It has the readiness marker and recent successes, so the status patch turns a deferred or failing launch into `ready: true`. m14 and m20 have no marker. This is an inference from the record and the code.

### g1-m17 and g1-m22: a held stage that never degrades

- `waiting`, `native`, refusal `stage-held`. `degraded: null`.
- Degraded readiness needs a recorded failure of the held stage that still applies. m22's failure is from a digest whose stage inputs changed since (`readyFailureAppliesV1` false); m17 has no fault text at all. So nothing is probed and nothing is offered. m02, m16 and m18 have a failure that still applies, or a marker.
- Since: unknown. Last native runs 22 December 19:15 (m17, stalled) and 08:35 (m22). m17 was ready once (5 December); m22 never.
- Both have an execution worker and serve sealed code. m17 also reports `only receives: publish ground unsealed` (`fleet status`), as does m20.

## What each could serve today

Probes exist today only for `cargo`, `tools`, `run`. "Likely" means not probed.

| Worker | Installed repo, toolchain | Packages | Could serve safely |
|---|---|---|---|
| m14 | yes (probes pass: record withholds nothing) | **no** | `cargo`, `tools`, `doctor`, `leases`, `cache`, `clean`; not `test`, `typecheck`, `graph`, `run` |
| m20 | yes (same) | likely (worker registered, sync passed on 21 December) | the above, likely also `test`, `typecheck`, `graph`, `run` |
| m17 | likely (serves) | doubtful: an old failure tail says no TypeScript compiler | unproven; the probes decide |
| m22 | likely (serves) | unknown | unproven; the probes decide |

## The fix (staged, not landed)

Stage `~/.local/share/semio/ready-serves-stage` (`tree`, `base`, `stage.json` with base hashes): 12 changed files and 1 new. Base equals live for every changed file (checked 06:25). **No file is shared** with `common-batch-4-stage` (131 files), `common-batch-5a-stage` (164) or `common-batch-5b-stage` (73). Claims held by agent `ready-serves`.

Files, under `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/`:

- `🟦️.ts`, `🧬️schema/🔣️.json`
- `🩹️degraded/`: `🟦️.ts`, `🐍️.py`, `🧪️vectors.json`, `🔬️probe/🟦️.ts`, `🧪️tests/{🟦️.ts,🔬️probe.test.ts,loop.test.ts}`
- `🧪️tests/✋️held-stages/`: `🟦️.ts`, `🔣️.json`, `🐍️.py`, `🚪️installed.py` (new)

Rules now:

1. A stale stage that a held stage blocks is no predecessor of a stage it does not block, so `dependencies` starts while `native` is held. A held stage is still never started; the holds file is untouched.
2. A stale held stage with an installed repo is always degraded, with or without a failure record.
3. A capability is withheld when a need it requires failed its probe. While a need has no answer yet, a worker keeps what its record offered when the readiness loop started and adds nothing. A worker that offered nothing (m14, m20, m17, m22) offers only what is proven. The worker is ready when at least one capability is offered.
4. The record has `missing` (the first failed need) and says it in `en` and `de`.
5. While `native` **or** `self-reinstall` is held, every stage launch carries the reinstall brake (before: `self-reinstall` only).

## Do the holds stay effective?

**Yes for the loop's runs, with one limit that cannot be removed in this stage.**

Trace of the `dependencies` run (`repo dependencies sync --all`, the installed binary):

- The only way found from it to a held action is the installed repo's self-reinstall: `reinstall::heal` (stale contract, drifted workspace, Cargo ingress, `tools exec`) starts `repo run repo-mcp:install`, which builds, signs and replaces `repo`. All those sites pass `enabled()`, which the brake turns off.
- The package install runs `--ignore-scripts`. Its producer environment drops `BUN_*`, `NPM_CONFIG_*`, `HOME` and the like, and keeps the brake.
- No path from it to the fleet-host signing was found (identity is used by the `fleet-host` stage, the launcher install and worker-status).
- The loop itself starts no other stage: with a stale held `native`, only `dependencies`.

Tests, in `🧪️tests/✋️held-stages/🟦️.ts`:

- `a held self-reinstall or native action is never reached from the loop: no held stage and no install runs for any set of current stages` (all 128 sets).
- `a held self-reinstall or native action is never reached from the loop's dependencies run: the installed repo it starts cannot replace itself` (runs the loop's real command against a stand-in installed repo; four hold states, four inherited environments, also through the package producer environment).

Both fail when the guard is removed: no brake, brake for `self-reinstall` only, or a held stage allowed to run.

**Limit.** The installed binary knows one switch, the variable `SEMIO_REPO_SELF_REINSTALL`. The loop sets it itself from `holds.json` at every launch, so nothing on the machine has to set it and an inherited value cannot undo it. But the last hop is that variable. A variable-free block would need a new `repo` binary, which the hold forbids, or holding the install lock, which would block a person's explicit install. If a variable is not acceptable as the carrier, the fix should not land for held workers.

**Found beside it, unchanged by this stage:** the stage `repo-mcp` installs and replaces `repo` and no hold names it. It cannot start while `native` is stale, but it does on a held worker whose `native` is current. The brake does not stop an explicit install. This is your call.

## Tests

One file per process, `nice 15`, scratch clone of `🧰️framework`, pinned Bun 1.4.2, hub load 35 to 100. No typecheck, no cargo.

Changed tests, all exit 0: held stages 13, degraded contract 5, loop 11, probe 2.

All other test files under `🚦️ready` and `🚢️fleet-status` (153 files), each failure compared with the unchanged code in the same copy:

- Exit 0: 123 in the first pass. Three more passed on a rerun: the main readiness contract `🧪️tests/🟦️.ts` 76/0 (needs 225 s, cut off at 150 s), `🎯️probes` 4/0 (the scratch copy lacked `📋️build-owners.json`), `🛑️stop-sender` 10/0 (one failure in the first pass, not repeated).
- Exit 1, same counts and same failing tests as on the unchanged code (27 files):

| File under `🚦️ready` or `🚢️fleet-status` | pass/fail |
|---|---|
| `⏳️tools-grace/🧪️tests/📈️standing/🟦️.ts` | 0/1 |
| `⏳️tools-grace/🧪️tests/🔁️series/🟦️.ts` | 0/1 |
| `⏳️tools-grace/🧪️tests/🔄️handoff/🎞️fixture/🟦️.ts` | 0/1 |
| `⏳️tools-grace/🧪️tests/🔄️handoff/🟦️.ts` | 0/1 |
| `🌲️process-tree/🧪️tests/🚪️install-door/🟦️.ts` | 6/1 |
| `💓️beat/🧪️tests/🟦️.ts` | 10/2 |
| `💔️silence/🧪️tests/🔪️child/🟦️.ts` | 3/1 |
| `💔️silence/🧪️tests/🟦️.ts` | 6/1 |
| `📦️dependency-capacity/🧪️tests/🟦️.test.ts` | 1/1 |
| `📦️dependency-capacity/🧪️tests/🟦️.ts` | 5/4 |
| `🧪️tests/wrapper-disk.test.ts` | 2/1 |
| `🧪️tests/🌅️first-ready/🟦️.ts` | 6/1 |
| `🧪️tests/🎯️scopes/🟦️.ts` | 5/2 |
| `🧪️tests/💓️watchdog/🟦️.ts` | 0/10 |
| `🧪️tests/🔄️refresh/🟦️.ts` | 18/1 |
| `🧪️tests/🔷️tooling-compiler/🟦️.ts` | 4/1 |
| `🧪️tests/🧮️early-admission/🟦️.ts` | 6/3 |
| `🧪️tests/🧷️failure-log/🟦️.ts` | 11/2 |
| `🧱️stage-quiet/🧪️tests/🟦️.test.ts` | 2/1 |
| `🧲️fit/🧪️tests/🟦️.ts` | 8/1 |
| `🧹️ticket-generated/🧪️tests/🟦️.ts` | 16/1 |
| `🩺️workers/🧪️tests/stored-workers.test.ts` | 0/1 |
| `🪂️sealed-fallback/🧪️tests/🟦️.ts` | 10/2 |
| `🚢️fleet-status/🖥️hosts/🧪️tests/📇️summary.test.ts` | 0/1 |
| `🚢️fleet-status/🧪️tests/🗜️runtime/🟦️.ts` | 4/2 |
| `🚢️fleet-status/🧪️tests/🛡️guard/🟦️.ts` | 1/3 |
| `🚢️fleet-status/🧪️tests/🟦️.ts` | 44/9 |

These 27 are red already, partly perhaps because the copy is partial; they say nothing about this change beyond "no new failure". `💓️watchdog` and the four `⏳️tools-grace` files fail as a whole, so those areas are unverified.

On the old code the new tests fail (first round: probe 1, held stages 2, loop 3).

Still to run: typecheck, the Rust tests (also `reinstall`), a gate.

Incident: a first helper script of mine ran `bun test ./` over the whole scratch folder by mistake. I stopped it after about 3 minutes and ended the orphaned processes of my copy. No other process was touched.

## Immediate steps (your decision; none was run)

1. **Land the stage**, if a variable as the carrier of the brake is acceptable. It is the only fix for m17, m20, m22 and for m14's readiness, and it lets m14's `dependencies` stage start and so attach the image.
2. **m14, without code, on the machine by a person:** `SEMIO_REPO_SELF_REINSTALL=off repo dependencies sync --all`. It should attach the image and bring the execution worker back; it does not make m14 ready. A manual command is not stopped by the hold; without the variable it may rebuild and re-sign `repo`. Not tried.
3. `restart-ready` on m14 or m20: no help.
4. m17, m20, m22: nothing harmless helps without code.

## Not verified

- Nothing ran on a worker. The new probes, above all `bun -e` resolving `typescript` and `nx`, ran on the hub only.
- The Rust side of the switch: the test uses a stand-in that applies `reinstall.json`. That installed binaries honour the variable rests on the code and on their own log text (m02, m22).
- A hold set while a stage is already running does not reach that run.
- Keeping the offer across a restart is tested with in-memory ports, not with a real `ready.json` in the store.
- That `dependencies` succeeds on m14, m20 or m17 once it may start.
- m14's stuck promotion (`serving.json`).
- Why m18's digest is current again, and m16's mechanism (inference).
