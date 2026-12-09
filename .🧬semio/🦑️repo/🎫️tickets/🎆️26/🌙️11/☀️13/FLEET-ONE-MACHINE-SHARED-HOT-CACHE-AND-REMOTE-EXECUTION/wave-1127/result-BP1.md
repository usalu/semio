# BP1: land tests "hang at load under bunfig preloads"

## Verdict: not reproducible, no preload hangs (live checkout and own overlay)

Evidence (load average 55-80, host capacity gate saturated):
- Bunfig `[test] preload` has 4 entries (runtime-pin guard, orphans guard, scratch isolation, store fence). Each imports in 12-660 ms cold (0 ms for runtime-pin when pinned Bun is already running). None awaits a lock, daemon, socket, graph load or watcher; the orphans guard only starts an unref'd worker thread and calls setrlimit.
- A trivial test with each preload alone and with all four together: pass in 1-2 s, in the live checkout, in an unrelated cwd (`-c`), and in my own overlay (`~/.l/3f08/st-BP1-daba19`, own node_modules).
- 12 of the 13 land test files run green in 4-16 s with the live bunfig (two cargo-oracle files fail on a 5 s oracle timeout = load). Land main test file: module load 1.8 s; `-t "a dangling import"` 10.4 s with preloads vs 11.1 s with an empty bunfig.
- The runtime-pin guard re-execs under the pinned Bun (1.4.2) when `bun` is 1.3.14 (two "bun test v" banners); the user cache holds the pinned runtime, so it never takes the `delegate` (`repo tools exec`) route here.

## What actually looks like a load hang

Bun prints the file header only when the first test finishes, so a file whose first tests queue behind a gate prints only the banner. Three gates do that, all independent of the preloads (identical with an empty bunfig, and with `SEMIO_HOST_CAPACITY=off` the waits vanish):
1. The land test "a type error in the overlay refuses ... with the real compiler" runs the real `typecheck` gate, which asks the machine-wide capacity gate for a 4096 MB "typecheck compiler" grant (`withTypecheckCompilerCapacityV1`, unbounded wait). Under fleet load (spare < 0) it waited 29-65 s per request, several requests per file.
2. `repo stage test` / `repo test-file` queue the test file for a capacity grant (AP1's own log: "waits for a capacity grant ... 2670 s of 2700 s left"), plus overlay first build (full walk, ~30 min on this host), plus scheduler position (7 -> 5 in 15 min for my probe).
3. Tests with the default 5 s timeout fail under load 60+ (direct run with capacity off: 7 land tests time out at 5 s, they need 7-10 s). AP1's read-back test timed out at 90 s in both runs, with and without the bunfig; the bun 1.4.2 segfault in `ap1-nobf.log` was in the run WITHOUT the project bunfig.

AP1's "empty bunfig runs" comparison was between a direct `bun test` (no gate) and the runner path (gated).

## Change (guard, since there is nothing to fix in a preload)

Stage BP1a (`/Users/ueli/semio-wave-sp/1206/BP1/a`, queue id BP1a at the head of H403/queue.txt): 1 file, `🪦️orphans/🧪️tests/🟦️.ts`, two new laws:
- teeth: a preload that never settles is killed and reported as timed out within its bound (3 s);
- every `[test] preload` entry of the project bunfig, read from the bunfig itself, loads in a bare `bun test` process alone and all together: exit 0, under 60 s, and no `[capacity]` line in its output (so no preload can ever queue at the gate).
Direct run in my overlay: orphans file 13 pass / 0 fail (20 s); the two new laws 2 pass.

## Not changed / open
- The unbounded 4096 MB compiler grant inside land tests is by design (host protection); the stall is queueing behind a saturated fleet. Cheap relief for land batches: run the land test files with a grant-holding runner, use `--timeout 120000` and never judge a file by "no output after the banner" (check `[capacity] waiting` lines).
- `repo stage test BP1a` proof: see the line at the end of this file.

Proof status: `repo capacity run --memory=2048 -- repo stage test ~/semio-wave-sp/1206/BP1/a` was still in the scheduler queue (position 4-6) when I stopped; its pid is in generated/BP1/stage-a.pid and its output in generated/BP1/stage-a.out. Direct run of the staged file in my own overlay: 13 pass, 0 fail.
