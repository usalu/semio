# 🚀 XLSX Pane Boot Route (port 6272), Native Only

Companion script: [xlsx-pane-boot.sh](xlsx-pane-boot.sh). Prior evidence: `COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR` (ticket `🌙️11/☀️20`), read via its `claude-standalone-pane.md`, `browser-hosts.md`, `claude-pane-*.sh/ts`, `claude-fulls-serve.sh`, `claude-both-lanes.py`, `xlsx-source-cut.md`, `XLSX-WINDOW-PIN-VERIFICATION.md`. Nothing was built, started or published while preparing this. Only `zsh -n` and a `DRY=1` pass ran.

## Verdict

No route is confirmed to work end to end on the current tree.

- The native chain (catalog, engines, two wasm components, session, publish, support, activate, `claude-fulls-serve.sh`) is the best candidate. It is the only route with a recorded successful boot: the pane beacon reached `ready` and four refusal checks passed (Nov 25). Its opening and editing journeys failed then, and no later run is recorded that fixes them.
- The managed `repo ./📜️script.ts dev playground stdio-xlsx react prototype --source-cut` (Dec 6, `xlsx-source-cut.md`) reached Cargo preparation and never published or listened on 6272.
- `repo run ...:dev-stdio-xlsx-react-prototype` (named in the brief) is not in `package.json`, `nx.json` or `📋️project.json`. The real entry is the registry command `dev playground stdio-xlsx react prototype` (`🧰️framework/.../🎛️commands/🗂️registry/🔣️.json`).
- `.claude/launch.json` has no XLSX entry. It has `stdio-pdf-react` (port 6260), which runs a native serve, and `process3d-react` and `bim-react` for other playgrounds.
- No recent 2026-12-04 to 06 ticket boots a browser playground with a route not already covered above. Its notes mention the playground only through the managed `--source-cut` launch.

## 1. Built products (as of 2026-12-07 17:45)

| Product | Location | State |
| --- | --- | --- |
| Catalog (generated, gitignored) | `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/` | Dec 6 13:09. Contains `🎠️playgrounds.json` (lists `stdio-xlsx`, `-strict`, `-transitional`), `🔌️plugins.json`, `🦀️catalog.json`, `🧾️receipt.json` (6.9 MB). Fresh enough unless plugin manifests changed since. |
| Session | `.cache/b/p/m/browser/prototype/sessions/stdio-xlsx/` | Dec 6 03:21 |
| Stdio component core, `🗄️stdio` | `.cache/b/p/m/browser/prototype/modules/🗄️stdio/semio_hub_stdio_component.core.wasm` (395,421,773 B) | Nov 26 16:03. Predates the Dec 6 source-cut work. Freshness vs. current Rust source is unknown. |
| Office component core, `💼️stdio-office` | `.cache/b/p/m/browser/prototype/modules/💼️stdio-office/semio_hub_stdio_office_component.core.wasm` (254,286,471 B) | Dec 5 07:00 |
| Support shard worker | `.cache/b/p/m/browser/prototype/modules/🧵️shard/` | Dec 6 03:22 |
| Vite cache for 6272 | `.cache/b/p/m/vite/state/stdio-xlsx-react-prototype/` | Dec 6 03:58 (deps Dec 6 12:59). Marks a serve attempt, not a verified serve. |
| Engine wasm-packs | `.cache/b/p/m/browser/prototype/wasm-packages/{0eac…,901f…,c31d…}` | Nov 22 20:20 |
| Components in a cargo target | none | The ticket-local target from Nov 25 to 26 (`🗑️generated/claude-pane/native/`) is gone. No `semio_hub_stdio*.wasm` exists under `🌎️hub/target` or `.cache/b/r/m/u/c` (the cache entries there are 4-to-6-byte markers). |
| Port 6272 | not listening (checked 17:44) | |
| Toolchain | `rust-toolchain.toml` pins `nightly-2026-07-20` with `wasm32-wasip2`; installed. | |
| Bun | `.cache/b/t/m/bun/90987a…/bun`, Nov 20, executable | |
| `wasm-pack` | absent (`~/.cargo/bin`, `/opt/homebrew/bin`, `/usr/local/bin`; `.cache/b/r/m/cargo/home/bin` does not exist) | Blocks the engines step |

Conclusion: the catalog, session, support and modules exist, but the wasm components must be built again, since no current component wasm exists. The office `.core.wasm` is newer than the stdio one, and the modules are the published outputs, not the inputs `claude-pane-publish.ts` needs.

## 2. Command order (what the script runs)

Run with `zsh xlsx-pane-boot.sh` from this folder. `DRY=1` prints every step without running it. Set `REGEN_CATALOG=1` after manifest changes, `BUILD_OFFICE=1` after office or shared-codec changes, `ENGINES=1` after renderer changes (blocked until `wasm-pack` exists), `JOURNEY=1` to run the browser journey.

1. Preflight: bun, the prior scripts, catalog, `🌎️hub/Cargo.toml` exist; at least 30 GiB disk and 30% memory free; port 6272 not already listening.
2. `export SEMIO_PLUGIN_CATALOG=<catalog dir>`.
3. (optional) `claude-pane-generate.ts` under the guard.
4. (optional) `ENGINES=1`: `claude-pane-engines.sh`, then `claude-pane-engines-publish.ts`.
5. `cargo build -p semio-hub-stdio-component --target wasm32-wasip2 --profile wasm-prototype` in `🌎️hub`, under the guard, with `CARGO_BUILD_JOBS=2`, `CARGO_INCREMENTAL=0`, `CARGO_TARGET_DIR=.cache/b/tmp/xlsx-pane/target`. Up to 3 tries with 120 s pauses.
6. Office component, same command for `semio-hub-stdio-office-component`. Run only with `BUILD_OFFICE=1` or when the wasm is missing. A fresh target always lacks it, so the first run builds it.
7. Publish under the guard: `bun claude-pane-publish.ts stdio <stdio.wasm> stdio-office <office.wasm>`.
8. `bun claude-pane-support.ts` (needed after every bridge change; a stale shard worker fails with `original-turn.succession-unoffered`).
9. `bun claude-pane-activate.ts`.
10. Serve, detached and unguarded: `bash claude-fulls-serve.sh stdio-xlsx 6272`, log `🗑️generated/pane/vite-6272.log`, pid `vite.pid`. Waits up to 900 s for the listener.
11. (optional) `bun standalone-pane-journey.ts` from the repo root.

Logs: `🗑️generated/pane/<step>.log` plus `boot.status`. The guard prints `guard waiting` or `guard admitted` at the top of each heavy log.

Guard: `resource-guard.sh` from this folder, `SLOTS=1`, admits when disk is at least 30 GiB and memory at least 30% free. It aborts a job below 12 GiB disk. It uses `.cache/b/tmp/claude-resource-guard/slot-1`, which is held right now by this ticket's own `xlsx-cargo.sh check` (pid 94116, started 17:41). The next heavy step waits until that check exits.

## 3. Estimates

Recorded values (from the prior ticket):

| Item | Recorded |
| --- | --- |
| Office component grant | 2,505 MB (the component memory gate admitted it) |
| Graph-plan or base-library grant | 2,048 MB |
| Browser build command reservation | 768 MB |
| Prototype receipt cap | 512 MiB per receipt |
| Component sizes | stdio core 395 MB, office core 254 MB |
| Managed launch with `--source-cut` | Dec 6, reached Cargo preparation and retries; duration not recorded; never listened |
| Native cold rebuild, Nov 25 | four attempts from 17:06 to 20:50, all exit 101 (about 55 min each on average, from 3 h 44 min in total) |

Estimates (not measured; treat as budgets):

- Preflight: under 10 s.
- Stdio cold build with `JOBS=2`: 1 to 2 h per attempt, 2.5 GB per rustc job, about 5 GB total. The Nov 25 history suggests retries are likely.
- Warm stdio rebuild after a small XLSX edit: minutes to tens of minutes.
- Office cold build: comparable to stdio, plus its own 2.5 GB grant. Skip it when the wasm is present.
- Publish, which transpiles about 650 MB of core wasm: several minutes, 1 to 2 GB.
- Support and activate: minutes or less, bun only.
- Vite cold start on 6272: under a minute expected; the harness allows 900 s.
- Journey: not recorded.

## 4. Findings to act on

1. The ALIGN ticket's cargo target breaks the 256-character rule. `🗑️generated/cargo/target` holds 18,770 files, and 11,919 of them have paths over 256 characters (code points). The ticket root alone is 137 bytes. The script therefore puts the target in `.cache/b/tmp/xlsx-pane/target`, outside the ticket. That conflicts with the "temp files go in the ticket" rule, so the coordinator should decide. Setting `XLSX_PANE_TARGET` overrides it. The script reports the count of over-256 files in its target.
2. `claude-pane-cargo.sh` (the prior ticket) waits for 60% free memory and runs both components. The new script waits for 30%, runs the guard, and builds the stdio component only unless the office one is missing.
3. The prior ticket's `claude-pane-*.ts` and `claude-fulls-serve.sh` are reused in place, so their own receipts and logs may still be written under the prior ticket's `🗑️generated`. Only stdout is captured here. Check that before deleting either folder.
4. The engines step cannot run: `wasm-pack` is missing, and the path the script expects does not exist. Renderer engines are not touched by XLSX Rust changes, so they are skipped by default. That assumption is not verified.
5. Serving is detached, not guarded, because the guard waits for the job to exit.
6. Opening and editing in the pane failed at the last recorded run (Nov 25). A booted pane is not the same as a verified pane; the journey is the check.

## 5. Uncertainties

- Whether the Nov 26 stdio module includes the Nov 25 fixes (natural-file single-turn decode, namespace declarations). The script always rebuilds the stdio component from current source, so this only matters for the office part.
- Whether `claude-pane-publish.ts` and `claude-pane-activate.ts` still work against the current catalog (not run since Nov 25 to 26).
- Whether the Dec 6 vite serve on 6272 ever started successfully.
- Real build times and peak memory for both components on this host. No measured run exists after Nov 26.

## 6. Optional follow-up for the coordinator

Add a `.claude/launch.json` entry that runs `zsh .../xlsx-pane-boot.sh` on port 6272, the way `stdio-pdf-react` uses its serve script. That is a configuration edit, so it was not made here.
