# 🧾️ The valid patches of the waiting turns, in order

State 2026-12-23, midday: the split of the dashboard terminal is in, and every patch carries its complete lock rows. Applied in this order, without tolerance for shifted lines, to copies of the live files after `live-group` (11:30): every one fits. The whole of it compiles together with P0 and P9 to P15 (`../build.md`); the turns alone, one after another, were not compiled.

**Turns 8, 11 and 12 now come from this folder too.** The versions in `command-contract/`, `dashboard-views/` and `developer-tools/` are older than the sync chain.

**The split needs `ports/red-tests/dashboard-cli-scenario.patch` in live first.** The chain here was cut with that patch in place.

**Turn 10 needs `live/command-tree-rows-test.patch` in live first.** That test builds the command tree and fails when a command has no row in `root.json`. Turn 10 replaces it by a stronger one that checks both directions.

| Turn | Valid | Files (new, deleted) | Replaces |
| --- | --- | --- | --- |
| 8 | `turns/turn8.patch` (cut again after the chain) | 120 (0, 0) | the six `convert.py` calls and `--shrink`; adds the missing dependency of `🪪️session`, leaves out the `core.json` row that is live |
| 9 | `turns/turn9.patch` | 29 (12, 0) | the steps in `admin-commands/turn9.md`, unchanged result |
| 10 | `turns/turn10.patch` (cut again after the chain) | 82 (7, 0) | `one-catalogue/turn10.patch` and its scripts; see "Turn 10" |
| 11 | `turns/turn11.patch` (cut again after the chain) | 108 (24, 0) | all ten steps of the turn; `claims.py` fitted to `claims(&Journals, …)` |
| after 11 and `repair-11` | `turns/split-terminal-flow.patch` | 34 (10, 0) | nothing; new crate `terminal-flow` above `terminal-core`. Compiled and tested with the rest; all 515 crates are under every size limit with it |
| 12 | `turns/turn12.patch` (cut again after the chain) | 34 (0, 4) | `wire.py`, `retire.py`, `root-tools.py`, `rest-of-gate.py`; leaves out the downloads block that is live, keeps its other 8 files |
| 13 | `turns/turn13.patch` | 20 (3, 0) | the four `broker-2` patches, unchanged result |
| 14 | `../cache-gc/turn14.patch` | 16 (3, 0) | `doctor-tests`, `install-floor`, `claim-helper`, `closure-content/port.py` |
| 15 | `turns/turn15.patch` | 165 (15, 2) | the eight steps of the turn, unchanged result |
| 18 | `turns/turn18.patch` | 18 (3, 0) | two `cross-targets` patches, `lock.py`, unchanged result |
| 19 | `turns/turn19.patch` | 26 (10, 0) | `command-speed/apply-index.py`, `apply-search.py`, unchanged result |
| 20 | the owner's steps in `go-removal/` | 131 (24, 57) | nothing; applied cleanly in my copy, its result fits after turn 19 (7.7 MB as a patch, so not stored; one of its files moved with the chain, whether the owner's steps still run on it is not checked) |

Paths starting with `../` are relative to `ports/outcome-packages`; `turns/` is this folder. "Unchanged result" means: exactly what the owner's steps wrote in my copy, as one patch.

Apply one: `git apply --check <patch>`, then `git apply <patch>` from the root. New and deleted files carry git headers; with macOS `patch` add `-E`, then count the empty files.

## Turn 10

The first version of `turns/turn10.patch` (63 files) was wrong: my replay ran two of the owner's four scripts, so the answers inside the server process were missing. The second version is the owner's cut (`one-catalogue/turn10.patch`, 77 files) joined with turns 8 and 9; the owner's cut alone is refused after turn 8 (six places where turn 8 names an outcome and turn 10 redirects the output; both kept). It also repairs three faults of the owner's cut:

- Turn 10 replaces `effect` (query or command) by `effects`, but native-run's readers, live since 05:02, ask for `effect`; the build script of `repo-cli` stops there. `🗂️queries/🏭️catalogues`, `🧭️invocation/🟦️.ts` and two TypeScript tests now read `effects`: a query is what only reads, here or on another machine. A flag that adds writing (`--fix`, `--repair`) makes its operation a command. For that `--repair` of `cache verify` now declares that it deletes, and the read-only tool `cache_verify` no longer offers it. One operation answers differently than before: `remote-execution workers` becomes a command, because its row says it writes. Three cases in `query-route.json` (in `repair-10.patch`) hold `doctor`, `cache verify` and `remote-execution workers` as commands.
- The MCP entry names `crate::run_captured`; the function is `crate::repo_cli::run_captured` (three places).
- `holder` of the claim command calls `Directories::look` without its new fourth argument.

## Repairs that belong to a turn

Found by compiling the copy with all turns in place. Without them the turn does not compile. Apply each directly after its turn, before the build:

| Patch | After turn | What it repairs |
|---|---|---|
| `repair-8.patch` | 8 | Two expected exits follow the contract (2 for a wrong command, 75 for deferred). A test of `repo-cli` calls `run_on_root` without the argument turn 8 adds. Only tests are affected. |
| `repair-9.patch` | 9 | Also: `fleet mesh call` folds an unknown exit number of the peer to `failed` in both languages of the code, and its case says so. `fleet hostname` hands on `language`, which does not exist there; it is `voice`. The file is live already, but nothing compiles it before turn 9 adds the `mod` line. |
| `repair-11.patch` | 11 | The requests of the ticket outbox to the server ended their lines with the letters `\r\n` instead of line ends; a case now reads the raw bytes. Three imports: `ask_first` in the work reader of the dashboard terminal, `handover` in the daemon's clients and lifecycle (it lives in `dashboard_wire`). **The cursor in the windows Builds and Blockers was stuck** on the first row without an action, because every repaint chose it again. Tests: the key `g` is taken by the blockers window, the command tree and the registry contain more rows, one confirmation instead of two, proof rows for the handover and for the 14 replay scenarios (the list still held seven old titles, red on live too). |
| `repair-10.patch` | 10 | Two places still read the removed field `effect`, so queries were not recognised as queries (`🕸️graph/🦀️rust`, `⚙️operations/🟦️.ts`). Tests of the MCP tools read one page of 64; turn 10 publishes 86. The recorded tool list gains five tools and loses `fleet_collect`. Three cases for the kind of an operation. The MCP tests use a new request number for each page. |
| `repair-12.patch` | 12 | `language-flag.json` lacks the five new commands. |
| `repair-14.patch` | 14 | One line in a test of `cache-gc-reader` still asks for the removed field `record`; the test does not compile without this. |
| `repair-19.patch` | 19 | Two tests of the source index rest on wrong assumptions (`.md` files, a later `.gitignore`). |
| `repair-20.patch` | 20 | The command table still names `benchmark`, whose function turn 20 removes; the recorded MCP handshake lacks the tools of turn 10. |

## Known before the build

- `Cargo.lock` matches the manifests after every single step (all workspace members compared by script, versions of external crates unchanged). Before, turns 9, 10, 11 and 15 left rows out. That `--locked` accepts it is not yet confirmed by Cargo: a direct call of Cargo in the copy was refused, because the toolchain demands the repo launcher.
- The law list on live is out of step today (32 findings it does not name, moved by the crate split), so the Rust law test is red on live until turn 8 brings its list.
- `.ps1`, `.yml` and `.go` files were not parsed; JSON, TOML, Python, shell, Rust and TypeScript syntax was.
