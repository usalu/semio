ready to land: /Users/ueli/semio-wave-sp/1203/N3/stage

# N3 - `repo check <file...>` (wave 1203)

Queued as `N3 /Users/ueli/semio-wave-sp/1203/N3/stage U1b,U3`.

## What it is
New module `📚️library/🏗️build/🔎️file-check/` (schema-first `🧬️schema/🔣️.json`, bilingual en/de messages, typed `Result`), wired as the catalogue operation `check` (`repo check [--json] [--strict] [--] <path>...`), early TS dispatch in `📜️script.ts` like `claim`, freeVerbs (no graph), MCP `check` tool, Rust launcher verb list (`BUILD_VERBS` is generated from the catalogue; entrypoint schema + fixture updated).
- TS/JS: every static/dynamic/require specifier against a bundler-style resolver (relative + extension swaps + index, tsconfig paths/baseUrl via extends, package `imports`/`exports`, node_modules walk-up, exact-case entries, emoji/U+FE0F near-miss hints).
- Rust: `mod`/`#[path]`/`#[cfg]`, `use crate::` leaves, crate registered as workspace member (Cargo workspace reader scoped to one folder, ~70 ms).
- Any file: path length limits, owner registry `📋️build-owners.json` (stale rows, unregistered manifests), suite routing (unrouted test file, suite-table drift).
- Exit 0 clean, 1 error (warning with `--strict`), 2 usage, 130 cancelled. No graph, no compile.

## Proof (no overlay; the overlay build was throttled and abandoned per coordinator, its pids and ~/.l/3f08/boot-N3 removed)
A real-copy mirror (module folder, operations, command, mcp, cli copied from live + stage; everything else symlinked to live):
- `🔎️file-check/🧪️tests/🟦️.ts`: 14 pass, including TypeScript compiler oracle (`ts.preProcessFile`, `ts.resolveModuleName` with in-memory host), independent Python oracle (`🐍️.py`, Rust + registry), JSON result validated against the schema, en/de, strict, cancellation, and a real-checkout test of its own sources (0.45 s).
- `⚙️operations/🧪️tests/🟦️.ts` (help snapshot, regenerated fixture in stage) and `🛗️requires`: pass.
- `⌨️command/🧭️selection` tests, `🔌️mcp/🧪️tests/🏗️build-surface`, `⌨️cli/🧪️tests/🚪️entrypoint`: pass.
- Timing on the live checkout under load ~70: one TS file 29 ms, one Rust file 306 ms, `📋️build-owners.json` (5201 rows) ~4.0 s (worst case, near the 5 s budget when the machine is idle it is far below).

## Fixes made while proving
Message placeholders filtered per template; near-miss hint no longer fires on a pure extension swap; fixture `@scoped` package paths; fixture rows TypeScript itself disagrees on (`x.require(...)`, trailing-slash directory, `?raw` suffix) marked `oracle:false`; requires fixture order. Generator: `🧰️scripts/N3/mkfixture.py`; stage edits: `🧰️scripts/N3/edit-shared.py`, bases: `mk-stage.py`.

## Not run / limits
- `help-offline` CLI test (real `repo check --help` through the script) and `🗂️suites` law tests: need the train overlay; the suites tests pointed at live paths. The new suite `build-file-check` is in the staged `🗂️suites/🔣️.json` (U1b also edits it: lander must rebase).
- Go planner vectors for the MCP `check` tool, cargo/rustc compile of the Rust launcher: not run.
- The MCP golden fixture `🏗️build-surface.json` live copy was corrupt at one point; edits anchor on `typecheck-basic`.
- L9 (`repo replica guarded-write`) is not live (its stage was refused), so the hook is only documented: run `repo check <file>` as the precondition of a guarded write; not wired.
- Rust crates whose manifest is not in an ancestor directory get only the lenient `mod` check; no `rust.file.unreachable`; taxonomy name admission is not checked.
