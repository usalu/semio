# 📏️ Layout plugin status: Claude coordinator, 2026-12-14 01:20 CET

## Progress

The Layout plugin has not yet run end to end. No browser session has opened it, which matches every earlier report in this ticket.

The target is now concrete. End to end means three things:

- the `layout-react` dev server serves the plugin on port 6079 (`repo ./📜️script.ts dev playground layout react prototype`; see `.claude/launch.json`);
- the existing Playwright probe [claude-layout-acceptance.mjs](claude-layout-acceptance.mjs) drives boot, demo document, frame and page mutations, undo/redo, selection, exports, reload and tab lifecycle, with one screenshot per step;
- the Layout Rust workspace (`✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml`) and the TS suite (`@semio-tech/layout-js:test`) compile and pass.

The note plugin was closed the same way (see the NOTE-PLUGIN-END-TO-END ticket).

## Problems found and fixed this session

1. **Disk was full.** 18 GiB were free, and the dependency image needs about 29 GiB. Garbage-collecting the CAS cache freed about 40 GiB, which leaves 59 GiB free.
2. **A stale native receiver blocked `repo cache gc`.** The folder `.cache/b/l/boot-recovery` held only committed journals. I moved them to `🗑️generated/claude-1214/boot-recovery-archive/`, and the collector ran after that.
3. **A peer overwrite deleted framework functions.** A last-writer-wins write from `g1-server` removed `requireNativePersistentStateCustodyProofV1` and `withNativePersistentStateCustodyProofV1` from `🧰️framework/🔨️modules/🏃️process/💾️state/🟦️.ts`. Four importers still use them, and the `draw-drawing-graph` generator that every repo Cargo build runs was failing because of it. I restored only the `custody-proof` region, taken from the replica's lost copy (`.cache/f/lost/1797205038976-000000-g1-server/...`).
4. **Found, fix in progress: a broken Layout Cargo manifest.** The workspace member `🧵️text-engine` inherits `semio-s-artifact-layout-layout-metadata-index` from `workspace.dependencies`, but the root `Cargo.toml` never declares it. Cargo refuses to load the whole workspace, so no Layout Rust code can compile in any route. I was writing a checker for every such missing entry when I was interrupted.

## Open blockers

- **The dependency image is missing.** `node_modules` points to `.cache/b/d/m/j/82816453106c24a5663a`, which does not exist. As a result:
  - every TS test fails (`@semio-tech/process/routing` cannot be resolved);
  - the dev server fails (`SEMIO_DEPENDENCY_STORE_DANGLING`);
  - `repo typecheck` fails;
  - the `repo` self-reinstall fails, so `repo cargo` refuses with "binary outdated".

  A `repo dependencies ensure` run is going now, with disk available.
- **Every `repo` call fails with EINTR.** Plain `repo` and Cargo calls end with "Interrupted system call (os error 4)" and "Could not locate working directory". The desktop preview runner cannot read `~/Documents` at all (getcwd: Operation not permitted). This looks like macOS file-access permission plus the replica daemon rewriting the tree. The dev server therefore has to run from Bash, not from `preview_start`.
- **The graph cannot be published.** `repo graph` stops with "graph custody store refused the publication: Unsupported", and `show_projects` cannot read a graph.
- **The semio MCP server does not connect.** It timed out, so the repo MCP tools are not available in this session.

## Expected next steps and finish

1. Finish the manifest fix, then run native `cargo check` on the Layout workspace and fix the real compiler errors.
2. Once dependencies are installed, run the Layout TS suite, start the dev server and run the acceptance probe.
3. Fix whatever the browser run shows.

No reliable finish time can be given until the first browser run shows how many integration failures there are. Once dependencies land, I expect the compile and manifest layer to take hours, not days. The browser layer has never been exercised, so its size is unknown. The areas I expect trouble in are the WASM guest staging for Layout, export paths, and host teardown, which earlier reports also flagged.

## Resource use

Resources have been under-used. So far:

- two Haiku exploration agents and no Sonnet implementation agents;
- a CPU that was mostly idle while waiting on infrastructure (load about 4.7 on 10 cores);
- fleet readiness that earlier reports put at zero ready workers.

The work has been serial because every route depended on the same missing dependency image. Once the manifest and dependency blockers clear, the plan is to run these in parallel:

- Sonnet agents, one per failing crate cluster in the Layout workspace;
- one Sonnet agent on the TS suite;
- Haiku agents on probe triage;
- native Cargo with up to 6 jobs.

## Clean long-term speed improvements

1. **Make the dependency image self-healing and checked before work starts.**
   - Any command that needs `node_modules` should rebuild a dangling image itself, with a disk preflight and automatic CAS collection, instead of failing with a hint.
   - A missing image must never block the reinstall of `repo` itself. That is the bootstrap cycle seen today: reinstall needs dependencies, and the dependency install needs a current `repo`.
2. **Detect stale overwrites in the replica.** If a write would delete exported symbols that other files still import, it should be rejected or flagged, and the lost copy should be surfaced to the agents who touched that file. Today the deletion only showed up as a generator SyntaxError far downstream.
3. **Keep the plugin manifest invariant in CI.** Add a cheap, language-agnostic test that every `{ workspace = true }` dependency in a plugin workspace resolves. It runs in milliseconds, with no Cargo and no graph, and would have caught finding 4 at the edit that introduced it.
4. **Give every plugin one authoritative "end to end" command.** For example `repo run @semio-tech/<plugin>-plugin:acceptance`, which runs serve, wasm staging and the Playwright probe, and writes a report. Today every plugin ticket invents its own scripts, and this ticket holds over 4,000 files of status notes nobody can act on.
5. **Keep a single short status file per ticket.** It should hold current blockers, the exact commands to run and the last result, and agents overwrite it rather than appending new reports. That avoids the current pattern of many timestamped continuation files whose wording is too compressed to act on.
6. **Fall back predictably when a repo command cannot run.** When a sealed or immutable `repo` route is refused, it should name a native command that is permitted and still records its result in the ticket, so agents stop losing hours to infrastructure errors.
