# Dashboard views: builds, blockers, operations

## Findings (checked in the code)
- No blocker code in `🎛️dashboard/🖥️terminal`; `semio-framework-repo-blockers` offers list/show/report/confirm/triage/resolve in process.
- `Body` has no view of runs; only `RunLookup` (one id typed by hand).
- Data for a work view exists and is cheap: `.cache/f/runs/<id>/{run.json,output.log}` (1199 records), `repo scheduler status --json` (36 ms: running, queued, finished), `repo capacity status --json` (grants, queue, waiters, unit waits), `repo leases status --json` (holders, waiters).
- Blocking read on the interface thread: `🗂️plane/🦀️.rs:535` (`ticket_folder_files`).
- `repo run-record` has `show` only. No operation cancels a run.

## Views
Three new window kinds; every list is a list widget of pure rows (same data, same text on every terminal), every state is a word, keys come from the keymap.

| Window | Keys (prefix ctrl+b) | Data |
| --- | --- | --- |
| Builds | `b` | runs + scheduler + capacity + leases |
| Run | `enter` in Builds | run.json + tail of output.log, followed |
| Blockers | `g` | blockers store |

### Builds, 80 columns
```
┌ Builds ──────────────────────────────────────────────────────────────────────┐
│running 3 · queued 2 · failed 4 · memory 9216/13108 MB                        │
│Show: all   (enter changes)                                                   │
│running   4m12s  repo run @semio-tech/repo-mcp:install                        │
│running     31s  repo cache gc --reclaim=12582432768 --area=unit-cache,…      │
│queued    2m05s  repo test-rust repo::blockers · waits: memory, 2 ahead       │
│failed       1s  repo graph · exit 1                                          │
│finished  1m40s  repo typecheck                                               │
│Leases: 1 held, 0 waiting                                                     │
└──────────────────────────────────────────────────────────────────────────────┘
 ctrl+b controls  enter open  esc back  ctrl+b i filter
```

### Builds, 160 columns
```
┌ Builds ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│running 3 · queued 2 · failed 4 · finished 484 · memory 9216/13108 MB · headroom -2066 MB                                                                 │
│running   4m12s  2048 MB  repo run @semio-tech/repo-mcp:install                                                                                           │
│queued    2m05s           repo test-rust repo::blockers · waits: memory, 2 ahead · agent fa9ea142                                                         │
```

### Run
```
┌ Run 20261222T132132058Z-82452-8rw6yi ────────────────────────────────────────┐
│repo test-rust repo::blockers                                                 │
│State: failed · exit 101 · 1m40s · PID 82452                                  │
│Cancel: only while running          Run again                                 │
│Failures (enter jumps to the line)                                            │
│  line 214  test ranking::orders_by_score ... FAILED                          │
│Output (live, newest last)                                                    │
│  213  running 12 tests                                                       │
│  214  test ranking::orders_by_score ... FAILED                               │
└──────────────────────────────────────────────────────────────────────────────┘
```
Confirmation replaces the action row and names the target; nothing happens on `esc`:
```
│Stop process 82452 (repo test-rust repo::blockers) and its children?          │
│  Yes, stop it                                                                │
│  No                                                                          │
```
Who can stop what (shown in the view): a run of this machine — here, by its recorded owner process (pid and start time are checked first); a queued or running scheduler job — `scheduler cancel`; a lease — only its holder, shown by pid; an agent's job — only its agent client.

Queued job rows offer Cancel and Priority (top, high, normal, low), both confirmed.

### Blockers, 80 columns
```
┌ Blockers ────────────────────────────────────────────────────────────────────┐
│open 7 · triaged 3 · resolved 41                                              │
│Show: unresolved   (enter changes)                                            │
│blocking P1 new       ×3  install capture blocks Rust edits                   │
│slow        triaged   ×1  capacity wait before every test                     │
└──────────────────────────────────────────────────────────────────────────────┘
```
Detail: summary, area, category, severity, reporter, suggestion, history; actions Confirm, Triage (decision, then priority), Resolve (typed resolution). Each names the blocker id in its confirmation.

## Structure
- `🖥️terminal/🏗️work` — crate `…-terminal-work`: the builds model (snapshot → rows), pure; `📥️read` reads runs, scheduler, capacity, leases off the interface thread with cancellation.
- `🖥️terminal/🚧️blockers-view` — crate `…-terminal-blockers`: list and detail rows over the blockers library.
- Schema first: `🧬️schema/🏗️work/🔣️.json` and `🧬️schema/🚧️blockers-view/🔣️.json`; shared cases (input → rows in en and de) with a TypeScript oracle that computes the same rows on its own and checks the schema with Ajv.
- Terminal core gets `Body::Runs`, `Body::Run`, `Body::Blockers`; loading state and `esc` cancel on every read.

## Order
1. Builds and Run (model, reader, window, actions).
2. Blockers.
3. Operations from `ports/one-catalogue` (derived, no hand-kept list).
4. Non-blocking ticket folder read; agent-job notice says who can stop; bilingual argument error; tests for keys, core, laws, wire.

## First screen (overview)

The overview answers three questions before its own entries: what runs, what waits for you, what failed.
One summary line, then at most three rows each, then `… n more`. Nothing to say: no rows at all.
Every row is a state **word** plus text (no colour needed) and `enter` opens it: a run opens Builds on that run,
a "for you" row opens Blockers on that blocker, the summary and `… n more` open Builds.
"For you" = blockers with status open (they need triage). "Failed" = failed, abandoned or lost, started in the last 24 h.
The rows are prepended; the selection is kept by identity, so late data never moves `enter` to another row.

80 columns:

```
┌ Overview ────────────────────────────────────────────────────────────────────┐
│running 2 · for you 4 · failed 2                                              │
│for you    install capture blocks Rust edits for every agent                  │
│for you    capacity wait before every test run                                │
│for you    flaky watch test                                                   │
│  … 1 more                                                                    │
│failed         1s  repo graph                                                 │
│abandoned      2s  repo bench run "quoted name"                               │
│waiting     2m05s  repo test-rust repo::blockers                              │
│running     4m12s  repo run @semio-tech/repo-mcp:install                      │
│Show files                                                                    │
│New task                                                                      │
└──────────────────────────────────────────────────────────────────────────────┘
 enter open · ctrl+b b builds · ctrl+b g blockers · ? keys
```

160 columns (same rows, nothing cut; windows opened from them split the screen):

```
┌ Overview ────────────────────────────────────────────────────────────────────┬ Builds ──────────────────────────────────────────────────────────────────────┐
│running 2 · for you 1 · failed 1                                              │repo graph                                                                    │
│for you    install capture blocks Rust edits for every agent                  │20261222T132100003Z-503-abc003                                                │
│failed         1s  repo graph                                                 │Status: failed · 1s · PID 503                                                 │
│running     4m12s  repo run @semio-tech/repo-mcp:install                      │Exit 1                                                                        │
│running     2m05s  repo test-rust repo::blockers                              │Run again                                                                     │
│Show files                                                                    │Back                                                                          │
│New task                                                                      │Output (newest at the bottom)                                                 │
└──────────────────────────────────────────────────────────────────────────────┴──────────────────────────────────────────────────────────────────────────────┘
```

German head line: `läuft 2 · für dich 4 · fehlgeschlagen 2`.

## Stuck change sets (turn 11, from a3eb3d)

The first screen's list reads `<checkout>/.cache/f/sets-stalled.json` (absent: nothing stuck): `version` 1, `sets[]` of `id`, `origin`, `size`, `seen`, `missingCount`, `missing[]` (at most 20), `sinceMs`, `command`. Writer not in the tree yet. `command` releases a set, so it is shown and confirmed by name, never run unasked.

## Turn 11, order

1. `glance.py --apply`
2. `apply.py --apply`
3. `python3 -B stalled.py --apply` (stalled sets and held rounds)
4. `python3 -B claims.py --apply` (claims the store has not confirmed; needs turn 7: `apply.py`, `apply-local.py`, `apply-claims.py` of command-speed). The phone app does not show the new `unconfirmed` member of `/plane` yet.
