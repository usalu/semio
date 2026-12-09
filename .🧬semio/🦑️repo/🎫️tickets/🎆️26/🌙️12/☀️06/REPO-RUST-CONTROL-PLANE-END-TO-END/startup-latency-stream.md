# ⚡ Stream F: Startup Latency of Local Queries

Measured 2026-12-06 on the integrated debug binary (unoptimized, ~200 MB, host load average 10-18, so every figure is a pessimistic upper bound). CPU time is given where wall time is noise.

## Before / After

| command | before (wall) | after (wall, warm) | note |
|---|---|---|---|
| `repo --version` | 5.5 s reported | 8-14 ms | no code change needed, see 1 |
| `repo --help` | 0.03 s | 12 ms | unchanged |
| `repo ticket list` (3622 tickets) | 2.7 s (7.8 s baseline); 3.5-14 s under load | 215-300 ms debug; index part 11-13 ms in a release build | text rendering of 3622 rows is ~100 ms of the debug time |
| `repo ticket list --json` | same as above | 123-200 ms debug | |
| `repo ticket list --status open` | same | 93-135 ms debug | |
| `repo ticket list --year 2026 --month 12 --day 6` | 27 ms | 27 ms | unchanged (day scoped) |
| `repo ticket show --slug <slug>` | 1.6-3.9 s (old slugs, full day walk) | 80-140 ms debug | slug lookup served from the index |
| cold first list (index built) | n/a | 1.0 s release / 1.4 s debug (once) | then incremental |
| `repo goal list` | 0.08 s | 30-50 ms | unchanged |
| `repo session list` | 0.03 s | 9-14 ms | unchanged |
| `repo todo list` | > 120 s (killed) | unchanged | not solvable without a change feed, see 4 |
| `repo interaction list` | 1.0 s | unchanged | reads every interaction of every ticket |

Output of `ticket list` is byte-identical before and after (`cmp` against the pre-change output).

## 1. `repo --version`

`version_lines` only stats the runtime executable and reads the 8 KiB `.toolchain.json` receipt of the two stores; it never provisions or spawns anything. The 5.5 s was the macOS first-exec verification of a freshly written binary: copying the binary and running `--help` the first time costs 3.0 s, `--version` 7.5 s, the second run 9-12 ms for both. The `version` row of the latency table (25 ms) already guards the path; `repo tools verify` stays the explicit verification path.

## 2. Ticket listing read model

Schema first: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/🧬️schema/🔣️.json` (`ListingIndex`, `ListingStamp`).

- One record per dated day folder: the listing summaries (slug, title, status, emoji, goal, parent, prompt already resolved) plus the stamps (kind, mtime ns, size) of every folder and `🎫️ticket.json` the listing of that day read.
- A warm read stamps the nodes (parallel over days), reuses a day whose stamps all match and rescans only a day whose stamps moved with the existing `read_visible_day` code, so parent and visibility laws are the same code as the full read.
- Event driven: `TicketService::with_index` makes every lifecycle event (open, close, reopen, change) refresh the day it touched; stamps cover edits made outside repo.
- Lives at `machine_state::path(root, [".cache","t","tickets-<fnv of root>.json"])`, written atomically (temp + rename), last writer wins, an unreadable or other-version file is ignored (full rescan). Deleting it is the rebuild switch.
- The GraphQL executor answers a `tickets` selection from the model only when every selected field is a listing field (`id year month day slug path uri title emoji prompt status goal parent`); anything else (interactions, summary, files, dates, ...) reads the documents as before. `RepoContext::ticket_summaries` defaults to `None`, so other contexts are untouched.
- `ticket_for_slug` (`ticket show/files --slug`, close, reopen) uses `find_by_slug_indexed`: newest day, slug order, reads only the returned document.

Known limits: a ticket document that appears inside an already existing non-ticket sub folder of a ticket is seen at the next rescan of that day (any other change of the day) or after deleting the index. The unfiltered `repo://tickets` MCP text embeds every interaction prompt and therefore still reads documents (its paged `repo://tickets/page` was already O(page)).

Tests: `🎫️tickets/🧪️tests/📇️listing-index/🦀️.rs` with the language-agnostic fixture `🎫️tickets/🧪️tests/🧫️fixtures/listing-index.json` (index equals `TicketService::list` element by element after every step: cold, warm, in-place edit, nested add, hidden stray child, second day, removal; corrupt index; cancellation; lifecycle refresh; parallel variant on the real filesystem with `serde_json` as the third party codec); `🔗️graphql/🗄️fs-context/🧪️tests/🦀️.rs` compares the light selection with the full read through the executor.

## 3. Audit of the other read-only verbs

| verb | wall (debug, warm) | verdict |
|---|---|---|
| session list, statute list, contributor list, draft list, tree, technology list, tools list | 9-25 ms | fine |
| goal list, checkpoint list, cache status, leases status, claim list | 40-90 ms | fine for debug; claim list is stream A |
| bundle list | 205 ms first, then fast | codebase scan cached |
| capacity status | 311 ms | samples the host, stream B |
| interaction list | 1.0 s | needs all interactions; follow up with an interaction projection in the index |
| todo list | > 120 s | scans every `.ts .js .rs .go .cs .py .md .json` file of the checkout (about 28 s user in the sample). A persisted model needs a change feed (the replica daemon journal or a watcher): validating tens of thousands of file stamps cannot meet 50 ms. Left as is. |

Profiling now has the phases `cli.tree`, `cli.parse`, `cli.action` in `run_on_root` (group `door`), so `SEMIO_REPO_PROFILE=1` separates parser start from the verb itself.

## 4. Regression guard

`repo bench latency` budgets (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/⏲️latency/🎯️budgets/🔣️.json`) gained `ticket-list`, `goal-list` and `session-list` at 50 ms each next to `help` and `version` (25 ms); the table test in `🧪️tests/🟦️.ts` lists them. Rust (`semio-framework-repo-bench-comparison latency`) and bun tests pass.

## Test runs

`cargo test -p semio-framework-repo-tickets` 28 passed (with `SEMIO_TEST_ARTIFACT_DIR` pointing at a short path; the pre-existing `whole_ticket_inventory_keeps_order_and_parent_laws` fails when the temp directory path pushes ticket paths over 256 UTF-16 units), `semio-framework-repo-graphql-fs` and `-graphql` green, `semio-framework-repo-cli ticket` green, bench latency tests green.
