# Status: Dec 15, 14:20

## Progress

- **k14 build:** the draw plugin worked end to end in en and de. Every journey passed, and browser-acceptance passed 13 of 13 in both languages. See `final-summary-dec15.md`.
- **k16 build:** confirmation build that adds the Dec 15 store and retained-clone fixes. It built at 06:33, after 12 attempts were refused for lack of memory.

| Journey | Result |
|---|---|
| tools-en | passes |
| layers-en | 37 of 38. Step 33 fails: after deleting with Backspace and pressing undo, the shape does not come back (`{"layers":1,"selected":0}`). |
| io-en | waited about 8 hours in the memory queue, then was refused (exit 2) |
| layers-de | still waiting for memory |
| tools-de, io-de | not run yet |

- **Running now:** a Sonnet agent is checking step 33: whether it is a harness flake or a regression from the retained-clone or snapshot-read changes. It will fix the cause and rerun layers in en and de. Results will go to `backspace-undo-k16-dec15.md`.

## When I Expect to Finish

1. **Step 33 diagnosis and fix:** about 1–2 hours.
2. **Remaining journeys** (io en/de, tools-de, layers-de, browser-acceptance en/de) on the running k16 server: about 1–2 hours. They have to run one at a time because of memory, as explained below.
3. **Closing:** reports, clean-up and ticket close, about 15 minutes.

Expected finish is about 17:00–18:00 today. If the fix needs a new build, add about 1–1.5 hours for the build, and longer if it is refused for memory.

## Problems and Fixes

All fixes are listed in `final-summary-dec15.md`. In short:

- **Draw product:**
  - paste ran twice
  - pen Escape
  - delete, undo and redo refused during long gestures (snapshot-read slots ran out)
  - the canvas could not take keyboard focus
  - the simplify-undo journey compared pixels instead of path geometry
- **Framework:**
  - retained clone was quadratic per turn and its close never finished
  - snapshot-read leases leaked on cold return
  - unit-cache: two compiles shared one rustc temp directory, which corrupted an rlib and broke linking
  - the uploader hot loop flooded `fseventsd` with file events
  - typecheck asked for a fixed 4 GB it could never get
  - snapshot false churn (about 110,000 files)
  - a misplaced window-config test target
- **Process:**
  - A subagent closed the wrong ticket; it was reopened, and agents may no longer call ticket tools.
  - Stale wait loops and dev servers were killed.
  - 4.9 GB of disk was reclaimed.

### New Today

- **The dev server holds memory all the time.** It keeps its 1500 MB grant for its whole life. Each journey needs another 1500 MB, and only about 900–1400 MB is left, so journeys queue for hours or are refused.
- **A refusal took about 8 hours.** io-en waited from 06:18 to 14:16 before it was refused, even though the gate's limit says "waiting longer cannot help after 15 s". The gate re-checks fast only when nothing of ours is running. As long as the server's grant was alive, it kept waiting.
- **I lost about 7 hours.** I waited on a single watcher for the "done" marker, which never comes when a step fails, and did no other work in that time. The watcher should have exited on the first failed step.

## What I Expect Next

- Step 33 is most likely a real regression from the Dec 15 store changes, since k14 passed. If so, the fix needs a rebuild, which takes about 50 minutes at 1.4 GB, if the gate grants it.
- Memory will stay the bottleneck: `fseventsd` holds 8.8 GB, and only a root restart frees it. Journeys have to run one at a time.

## Am I Using All Resources?

No. Being honest:

- **CPU:** 10 cores, mostly idle. The memory gate, not CPU, limits throughput.
- **Memory:** 16 GB in total, of which `fseventsd` holds about 8.8 GB and git about 1 GB. The gate keeps a 3.3 GB floor, so about 1.4 GB is left for real work.
- **Agents:** one Sonnet agent is running. I don't run more in parallel, because every one of them needs a memory grant to build or test, and extra agents only queue. Read-only audits (Haiku) are possible but there are no open audit questions on the critical path.
- **Fleet:** this machine was retired from writing to the fleet server on Dec 12. Lifting that is an administrator decision, so I can't offload work to other machines.

## Long-Term Speed-Ups

Ranked by impact. They add to the list in `status-and-speedup-dec14.md`.

1. **The dev server should release its memory grant once it is serving.** Serving static files and wasm needs about 100 MB, not 1500 MB. It should hold a light-lane grant, or ask for a build grant only for the build.
2. **The gate should refuse fast whenever its own runs could not free enough.** It should use the total held by our running runs, not "every run ended". A request that cannot fit while those long-lived grants exist should be refused or ordered within seconds, never after 8 hours.
3. **Journeys should run under one shared grant.** Today each journey is a separate capacity run of 1500 MB for a headless browser. One browser with one tab per journey, under one grant, would let all 6–8 journeys run in parallel inside about 2 GB.
4. **Pipelines should report failure as well as success.** `pipeline-31.sh` writes a status file with a terminal state (`done`, `failed:<step>`, `refused`), and watchers stop on any terminal state. This would have saved the 7 hours.
5. **Background daemons should be throttled by how many files they change.** The uploader alone created 7–9 GB of `fseventsd` memory. Every daemon should declare a budget for file events and back off when it is exceeded. `repo doctor` should report `fseventsd` size and the tree's change rate, and recommend the restart.
6. **Fleet fallback.** When the fleet refuses work ("no ready checkout candidate", origin retired), `repo` should say why in en and de and fall back to local execution automatically. A retired origin should also expire automatically after an audit, instead of needing an administrator.
7. **Incremental draw build.** The component build takes 50 minutes at 1.4 GB because it is memory-starved. With the unit cache warm and uploads allowed again, rebuilding after a one-crate change should take a few minutes. The unit-cache fixes from today are a precondition.
