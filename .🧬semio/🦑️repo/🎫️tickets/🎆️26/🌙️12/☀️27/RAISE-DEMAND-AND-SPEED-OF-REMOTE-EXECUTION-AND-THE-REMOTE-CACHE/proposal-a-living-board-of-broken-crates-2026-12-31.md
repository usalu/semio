# 🩺️ Proposal: a living board of broken crates

31 December 2026, 03:20, corrected at 04:20 after the first measured call. For the main session. Nothing of this runs yet.

## In short

- **Five workspaces cover about 93 % of all crates** (5,305 of 5,729), but not in five calls: the call over all of `🌎️hub` broke the memory limit after 65 s. `🌎️hub` alone needs about **32 calls** of about 1,000 crates.
- **Time: up to about 5 h for `🌎️hub`** by estimate, not 1.1 h. The calls overlap: 33,069 crate checks for 4,439 different crates. If the lane keeps what an earlier call has checked, it comes nearer to 1.2 h. Not measured.
- One machine is enough: **g1-m21**. It had room for such a job (2,048 MB) in 38 % of all readings last night; about 9 h a day if that also holds by day, which is not measured.
- Next: **one smaller measured call by hand** on g1-m21 (`semio-hub`, 1,484 crates). Its figures decide whether the stage is built this way.

## Why nobody sweeps

There are two programs, and I mixed them up at 03:03.

| Program | Board | Why it stands still |
|---|---|---|
| `fleet broken sweep` | the one you read: 2 broken, 9 ok, 5,039 unchecked | nothing starts it; only a person can. The hub's last try, 18 December, gave no Rust result (`code -1`), cause unknown |
| role `compile-health` | `--section=health` | the brake of 28 December. Without it, it would still not finish: it starts again from the first job at every landing |

Lifting the brake would not move your board. Proposal: **leave the brake on** and bring `fleet broken sweep` to life. It already judges crate by crate, keeps an "ok" until the text or a dependency changes, and knows the machine that edited last. Of `compile-health-memory-stage` only the memory parts are of use here. Details: `why-no-worker-sweeps-the-crates-2026-12-31.md`.

## What it costs

Counted from live's manifests (`what-a-pass-costs.py`); seconds from tonight's compiles.

| Tonight | Crates in the log | cargo | Per crate |
|---|---|---|---|
| puzzle 2D | 1,458 | 13 min 42 s | 0.56 s |
| drawing with tests | 690 | 5 min 38 s | 0.49 s |
| vcs | 185 | 53 s | 0.29 s |

These times already contain what came from the unit cache; I have no separate hit rate for them. Each call took 34 to 94 s on top.

| Way | Calls | One compiler, 0.5 s a crate, 60 s a call |
|---|---|---|
| every one of the 309 workspaces | 309 | 26 h (15 to 44 h) |
| the five that cover most, whole | 5 | 1.1 h: **not possible**, the first one broke the memory limit |
| **`🌎️hub` in portions of about 1,000 crates** | 32 | **5.1 h** if every call checks all its crates again, 1.2 h if none does |

The portions come from `split-a-check-into-calls.py`. The other four workspaces are not yet divided and not in these hours.

The five: `🌎️hub` (checks 4,444 crates), the root workspace (+688), the stdio oracles (+47), `🧰️framework` (+110), `✏️s/🔌️plugins/🔋️energy` (+16).

**How much changes:** 211 to 783 crates a day by their own text. With everything that depends on them it is 4,500 to 5,000 every day, because something at the bottom changes daily. So "only what changed" saves little; full rounds must be cheap. Whether they are depends on how much the lane keeps between two calls; the smaller call and a second one after it will show it.

**Days:** at 5 h for `🌎️hub` and about 9 free hours a day, one round a day is safe to expect. The three rounds a day that are allowed as a maximum need the short time.

## How it would run

1. **Order in each round:** crates changed in the last three days first, by name, in the workspace that covers them; then those with the most dependents; then the portions of the five workspaces. The rest (7 %) one workspace a round, oldest first.
2. **One call, one compiler, one machine**, lowest priority. Start only with 2,048 MB free (the limit for our compiles there today), calm memory, nobody waiting and 30 GiB of disk. With 3,072 MB it would starve: g1-m21 had that in 4 % of the readings. A waiting call of a person ends it. The lane stays, so the next start goes on where it stopped.
3. **Break off** when memory leaves calm. Two breaks in a row: pause until the next day.
4. **The hub never compiles**; a test of its own holds that.
5. **Who hears of it:** the board at once. One line through `repo fleet agents send` to the machine that edited last, once per break: crate, first error, file. We know the machine, not the person. Also a line to you when a crate with more than 100 dependents breaks.
6. **Within the hour?** For changed crates yes, while g1-m21 has room. On a busy machine not; the board then shows the age of every row.

## What this does not find

- Errors that only tests have. The five calls check libraries; tests would be a second step.
- What lies behind a broken crate: it shows as "blocked", not as "ok".
- Breaks on machines with unsent work: the board judges g1-m21's copy of live. For that reason not g1-m17 (1,545 unsent files).

## The first call, measured (03:56 to 03:58)

| | |
|---|---|
| Asked | all of `🌎️hub`, 4,276 crates, one compiler, g1-m21 |
| Ended | by our limit, 65 s after the start: memory left calm |
| Longest observed memory of the job | 4,862 MB, alone on the machine (6 readings) |
| Available memory | 6,001 MB before, 3,285 MB at the lowest |
| Compiled until then | 24 crates |

So the memory is not that of a compiler; probably it is Cargo's own plan for so many crates (inferred, not proven).

## Before the stage: a smaller call by hand

`semio-hub` alone (1,484 crates), check, one compiler, on g1-m21, after pack JSON's tests, with the limits above. It answers what I cannot calculate:

| Question | It would change the plan if |
|---|---|
| Peak memory | above 2,048 MB for more than single compilers (the largest measured compiler took 3.2 GB, 99 % below 0.8) |
| Disk of the lane | above 16 GiB, what a lane gets there now |
| Time | above 15 minutes: then 32 calls take longer than 5 h |
| How many crates are broken now | a break at the bottom blocks most of the rest |

Then the stage: order and covering calls, start conditions, the starter for named machines, the message, each with a test that is red today. The starter lands last and alone, with one switch to turn it off.

## Not certain

- The 93 % come from the manifests, without looking at features: a crate that is only an optional dependency may not be compiled.
- 0.5 s a crate comes from calls of 185 to 1,458 crates in other workspaces, not from `🌎️hub`.
- 38 % is one night, 18:28 to 03:17, with 2,048 MB free and memory normal. By day people work on the machines; not measured.
