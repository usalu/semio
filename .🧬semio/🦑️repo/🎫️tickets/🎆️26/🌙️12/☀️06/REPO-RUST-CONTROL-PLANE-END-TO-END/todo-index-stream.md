# 📇 Stream: Incremental Todo Index and Interaction Projection

Measured 2026-12-06 on this checkout (281,930 scanned files, 172,000 folders, load average 9-12, so every figure is pessimistic).

## Result

| command | before | after, warm | after, cold (once) |
|---|---|---|---|
| `repo todo list` | 135 s (full scan, 0 todos) | 20-50 ms debug and release | 40 s debug (4 workers), 51 s in the test harness |
| `repo interaction list` | 1.0 s | 40-50 ms release, 110-170 ms debug | one index build, shared with `ticket list` |
| `repo ticket list` | unchanged | unchanged (debug 0.26-0.31 s, release 70-80 ms with rendering) | |

- `interaction list` output is byte-identical (`cmp` against the output of the pre-change binary, 1084 rows).
- `todo list` output is byte-identical (`cmp` of the serialized scan and index lists in three rounds on the real checkout: full scan, cold index, stamp validated, journal validated). The real checkout carries no todo at all, so that proof is empty on its own; the fixture below carries the content proof.
- Journal path proven on the real checkout: adding a file with a todo comment is listed on the next call (370 ms the first time, which replays two minutes of journal), 20 ms after; removing it empties the list again.

## Design

Schema first: `📝️todos/🧬️schema/🔣️.json` (`TodoHit`, `TodoIndex`, `TodoStamps`, `TodoIndexScript`); tickets `ListingIndex` gained `interactions` (version 2).

### Todo index (`📝️todos/📇️index/🦀️.rs`)

Two files next to the ticket index (`.cache/t/todos-<fnv of root>.json`, `todo-stamps-<fnv>.json`), written atomically, last writer wins, unreadable or other-version files are ignored (cold rebuild), deleting them is the rebuild switch.

1. `todos-*.json` (the read model, 112 bytes here): per scanned file that carries todos, its hits (name, description, line), plus the journal point the model is current to. Keys are path segments with the folder `.todos.md` sorting first, so sorting reproduces the pre-order of `scan_todos` exactly; the todos are built by the same parsers (`parse_todo_markdown`, `parse_todo_comments`).
2. Journal path (macOS): `folder_watch::replay` asks FSEvents for everything that happened below the root since the recorded event id and volume UUID. Per changed path: a file is re-read, a removed path drops its hits (and everything below), a created or renamed folder is scanned as a subtree, a plain folder change is ignored (its files have their own events). Folders that the scan refuses (dotted, `node_modules`, `dist`, `build`) are ignored. A dropped or coalesced journal (`MustScanSubDirs`, dropped, root changed) falls back to the stamp path.
3. Stamp path (baseline everywhere, fallback after a journal gap or when the point is older than one hour): `todo-stamps-*.json` holds per folder its modification time, folders and per scanned file (name, mtime, size). A folder whose time matches reuses its listing; a file whose (mtime, size) match keeps its hits; anything else is re-read. Entries within two seconds of the recorded write time are re-read, the way a version control index treats a racy entry, so no content hash is ever needed. A stale table is safe: every disagreement re-reads. The walk is parallel (4 workers).
4. Cold build: same walk with an empty table. It reports every folder it enters to the observer (the context prints `🔎️ <folders> 📁️ <path>` on a terminal after one second, language neutral) and stops when the observer says so (`with_cancellation`, Ctrl-C); a stopped scan writes nothing.

No record is updated in place: a change replaces the hits of the paths it names (event driven, no CRUD).

### Journal barrier (`👀️folder-watch/📜️history/🦀️.rs`)

New `cursor` and `replay` in the existing folder-watch crate (FSEvents history, other platforms answer `None` and use the stamp path). Finding: the journal reports a change a few tens of milliseconds after it happened, so a replay right after a write missed it (the first journal test failed exactly there). `replay` therefore creates a marker file in a folder below the root (the index folder `.cache/t`, never replicated), repeats the replay until the marker is reported (changes are ordered, so everything earlier is in the answer), removes the marker and never reports it. The cursor is taken before the barrier, so a later replay is always a superset.

### Interactions

The ticket listing index stores each ticket's interactions as a raw JSON array (not decoded by `ticket list`), `TicketService::interactions_while` and `interactions_parallel_while` answer the whole listing with the interactions from it. `FsRepoContext::interactions` uses it and falls back to the full read when the index cannot answer.

## Files changed

- `🧰️framework/🔨️modules/📁️filesystem/👀️folder-watch/📜️history/🦀️.rs` (new), `.../👀️folder-watch/🦀️.rs`, `.../👀️folder-watch/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📝️todos/📇️index/🦀️.rs` (new), `📝️todos/🦀️.rs`, `📝️todos/🧬️schema/🔣️.json`, `📝️todos/📦️packages/🦀️rust/Cargo.toml`, `📝️todos/🧪️tests/📇️todo-index/🦀️.rs` (new), `📝️todos/🧪️tests/🧫️fixtures/📇️todo-index.json` (new)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/📇️index/🦀️.rs`, `🎫️tickets/🧬️schema/🔣️.json`, `🎫️tickets/🧪️tests/📇️listing-index/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔗️graphql/🗄️fs-context/🏠️context-core/🦀️.rs`, `.../🗄️fs-context/🔌️repo-context-port/🦀️.rs`, `.../🗄️fs-context/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/🎯️budgets/🔣️.json` (`todo-list`, `interaction-list`, 100 ms each), `.../⏲️latency/🧪️tests/🟦️.ts`

## Tests

- `semio-framework-repo-todos` 29 passed, 1 ignored (the real checkout comparison, run by hand: `SEMIO_REAL_ROOT=<root> SEMIO_TEST_ARTIFACT_DIR=<dir> cargo test -p semio-framework-repo-todos -- --ignored --nocapture on_a_real_checkout`). The language-agnostic history `🧪️tests/🧫️fixtures/📇️todo-index.json` (cold, warm, edit in place, new file and folder, a file that loses its todo, removal, a fresh write and a same-size edit inside the clock granularity) runs twice, stamp validated with exact `mode` and `extracted` counts, journal validated with the todo lists, each step compared with `scan_todos(FsTodoTree)` and with the persisted document parsed by `serde_json`. A third test covers a foreign index, a corrupt index and cancellation.
- `semio-framework-filesystem-folder-watch` 5 passed (new: the journal replays a write, a created folder and a removal, hides its own marker, refuses a foreign volume).
- `semio-framework-repo-tickets` 28 passed (listing index test now also compares interactions with the full read, serial and parallel), `semio-framework-repo-graphql-fs` 5 passed, `semio-framework-repo-bench-comparison latency` 2 passed.
- Not run: the bun test of the budget table (no `bun` on this host); the id list and the exemption list in `🟦️.ts` were updated and checked against the JSON by hand.

## Known limits

- The stamp path cannot meet 100 ms on this checkout: it stats 282,000 files and 172,000 folders and loads a 50 MB table (11-12 s in a debug build, in the test harness). It is the baseline for Linux, Windows and for a journal that is older than one hour (`TRUST_MILLIS`, FSEvents history is pruned by the system without telling; one hour is a conservative bound, not a measured one). A Windows USN journal reader and an inotify daemon are the missing feeds.
- A created or renamed folder is scanned as a subtree; the journal merges flags, so a plain folder change can look like a creation and cost an extra subtree scan (correct, only slower).
- `todo create/change/delete` still resolve their target by scanning the tree (`Todos::find_document`); only listing and search (`todos(filter)`) use the index. The next step is to resolve the target through the index and verify it with one read.
- Progress output is untested on a real terminal (it needs a TTY); cancellation is tested through the observer.
- `ticket list` loads 5.3 MB instead of 2.5 MB (the raw interactions are scanned, not decoded); measured no change in the debug binary.

## Follow-up round

Everything below was built with the shared recipe (`-j2`, target `scratchpad/t`).

### Done
- **Windows**: `folder-watch/📜️history/🪟️usn` (FSCTL_QUERY/READ_USN_JOURNAL, plain FFI, cursor = journal id + USN, unresolved parent gives `everything`). `cargo check --tests --target x86_64-pc-windows-gnu` passes for folder-watch and todos. Not run on hardware; reading the volume journal likely needs elevation, then the stamp path answers.
- **Linux feed**: `folder-watch/📜️history/📒️journal` (journal + lease + reader touch; cursor = journal id + byte offset; one fixture `📜️history-vectors.json` shared with macOS FSEvents and Windows). `cargo check --tests --target x86_64-unknown-linux-gnu` passes for folder-watch and todos.
- **Recorder home**: the dashboard daemon (`repo dashboard daemon serve --root`, already a long-lived root-scoped process, running for days here) now records the checkout on a scoped thread (`🌀️daemon/🚦️lifecycle`, Linux only, no idle exit, stopped when it stops serving). The graph service and `semio-repo-watch` were rejected as homes: they are project-scoped and filtered, and not guaranteed to run per checkout. Without a daemon the first listing still starts a detached `repo todo watch` (6 h idle exit) as zero-touch fallback; a fresh lease from either writer suppresses the other. The daemon crate was not compiled for Linux here (its dependency `libsqlite3-sys` needs a Linux C toolchain); the macOS build compiles its non-Linux branch.
- **Stamp table**: binary `TST1`, directory-mtime pruning, parallel workers.
- **Mutations**: `Todos::with_locator`; `change` and `delete` find the file via the index and fall back to a scan when the file no longer holds the todo.
- **Schemas**: `TodoStamps` describes the binary layout; `History`, `HistoryJournal`, `HistoryLease` added to the folder-watch schema.
- **TTY progress**: run in a real pty (python `pty`, `script` itself needs a tty on stdin) against the debug CLI with the index removed: the `🔎️ <count> 📁️ <path>` line appears every 64 folders and the index was written; the line is cleared with `\r\x1b[K` afterwards.

### Measurements (release, this checkout, 172494 folders, 282k files, machine under load of other builds)
- cold 33 to 55 s
- stamp path 0.66 to 2.2 s (scan of 172k folder stats 0.48 to 0.72 s when quiet, table write about 0.18 s, load 3 to 15 ms); under 1 s on a quiet machine, 2 to 4 s while builds run
- journal path 20 to 350 ms (20 ms steady)
- the stamp path is bounded by one `stat` per folder; `getattrlistbulk`/`fstatat` with directory fds would cut it further and was not done.

### Real checkout, seeded, full scan after every round
`SEMIO_REAL_SEED=<folder> SEMIO_REAL_SCAN=1` creates and removes a `.todos.md` and `.ts` todo files between 7 rounds (stamps and journal modes); the listing equalled `scan_todos` in every round (2 to 5 todos). Known limit unchanged: an in-place edit that leaves its folder mtime alone is seen by the 24 h verify pass only (or by the journal).

### Tests
folder-watch 6 passed; todos 30 passed, 1 ignored (the real-checkout test); tickets suite exit 0. The `🟦️.ts` budget test needs bun and was not run.

### Changed files (under `🧰️framework/`)
- `🔨️modules/📁️filesystem/👀️folder-watch/`: `🦀️.rs`, `🐧️inotify/🦀️.rs`, `📜️history/🦀️.rs`, `📜️history/🍎️fsevents/🦀️.rs`, `📜️history/🪟️usn/🦀️.rs`, `📜️history/📒️journal/🦀️.rs`, `🧬️schema/🔣️.json`, `🧪️tests/🦀️.rs`, `🧪️tests/🧫️fixtures/📜️history-vectors.json`
- `🛍️products/🦑️repo/🔨️modules/📝️todos/`: `🦀️.rs`, `📇️index/🦀️.rs`, `📇️index/📦️stamps/🦀️.rs`, `🧬️schema/🔣️.json`, `📦️packages/🦀️rust/Cargo.toml`, `🧪️tests/📇️todo-index/🦀️.rs`, `🧪️tests/🧫️fixtures/📇️todo-index.json`
- `🛍️products/🦑️repo/🔨️modules/🔗️graphql/🗄️fs-context/`: `🏠️context-core/🦀️.rs`, `🔌️repo-context-port/🦀️.rs`, `🦀️.rs`
- `🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/`: `🚦️verbs/🎯️planning-verbs/🦀️.rs`, `🚦️verbs/🦀️.rs`, `🌳️command-tree/🦀️.rs`, `🌳️command-tree/root.json`
- `🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/`: `🚦️lifecycle/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`
- `🛍️products/🦑️repo/🔨️modules/🎫️tickets/`: `📇️index/🦀️.rs`, `🧬️schema/🔣️.json`, `🧪️tests/📇️listing-index/🦀️.rs`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/`: `🎯️budgets/🔣️.json`, `🧪️tests/🟦️.ts`

## Follow-up round 3: platform stat lever, rebuild, pty

### Platform bulk stat: tried, measured, removed
Implemented `child_mtimes(folder, names)` behind a platform interface in folder-watch (macOS `getattrlistbulk`, Linux `statx` relative to the folder descriptor, Windows `FindFirstFileExW` with `FIND_FIRST_EX_LARGE_FETCH`, portable `symlink_metadata` fallback) with a test against `std::fs` and wired it into the pruned walk. The release benchmark on this checkout (20000 parents, 64576 child folders, best of 5) was:
- `getattrlistbulk` per parent: 5.26 s
- one `metadata` per child: 0.13 s (about 2 microseconds per stat)

`getattrlistbulk` enumerates the whole parent, files included, while the pruned walk already knows the child names, so it loses by 40x; a plain stat is not the bottleneck. The module, its test and the wiring were removed (greenfield: no dead code). The Linux `statx` and Windows variants were not measured.

### What actually dominated: queue contention
Per folder the workers took a mutex and called `notify_all`. The walk now keeps a local stack per worker, counts pending work with an atomic, and donates half of its stack to the shared queue only when a worker is idle (`take`/`work` in `📇️index/🦀️.rs`).

Release, this checkout, other builds running (load 9 to 14):
- stamp path settled: 0.28 s (before: 0.48 to 0.72 s scan, 0.66 to 0.9 s total)
- stamp path with recent changes: 0.69 to 2.7 s (re-read racy entries plus table write)
- journal path: 40 to 300 ms
- cold: 31 to 50 s

### Verification after the change
- seeded real-checkout run with full scan after every round (7 rounds, stamps and journal): listing equals `scan_todos` every round, 2 to 5 todos
- folder-watch 6 passed, todos 30 passed (1 ignored), `cargo check --tests` passes for x86_64-unknown-linux-gnu and x86_64-pc-windows-gnu (folder-watch and todos)
- `repo` rebuilt after the final daemon edit and the scheduler change (exit 0)
- pty run of the rebuilt debug `repo todo list` on a cold index: 2687 progress frames `🔎️ <n> 📁️ <path>`, and the output ends with `\r\x1b[K`, i.e. the clearing escape is emitted (137 s in a debug build)

### Changed in this round
- `🛍️products/🦑️repo/🔨️modules/📝️todos/📇️index/🦀️.rs` (worker scheduling, `take`)
- `🛍️products/🦑️repo/🔨️modules/📝️todos/🧪️tests/📇️todo-index/🦀️.rs` (seed and per-round scan in the ignored real-checkout test)
- no net change in folder-watch from the removed bulk-stat module; the full changed-file list of the previous round still applies.
