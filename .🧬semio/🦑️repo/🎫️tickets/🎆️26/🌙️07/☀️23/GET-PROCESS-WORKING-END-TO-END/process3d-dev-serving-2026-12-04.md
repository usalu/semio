# Process3D Dev Serving

## Findings

1. The canonical command is `repo ./📜️script.ts dev playground process3d react prototype` (React renderer, port 6022 per `🧪️tests/🧭️dev-route/🔣️.json`).
2. The earlier "source-cut" launches (`... process3d react prototype --source-cut`) could never start. The strict request schema (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json`, `PlaygroundRequest` allOf for `sourceCut`) admitted only the variants `s` and `generation3d`, so the launcher refused with the usage error. Fixed by admitting `process3d` there and adding the matching valid row to `🌱️birth/🧫️fixtures/source-cut-schema.json` (the schema-agreement test in `🌱️birth/🧪️tests/🟦️.ts` reads that fixture).
3. The plain launch is not stuck in a logic deadlock; it is starved or invalidated:
   - Wrapping it in `repo capacity run --memory=4096` makes the grant retained. Retained grants cannot lend to the child cargo-growth request (`📏️decision/🤲️lend/🦀️.rs`, `parent_view` only lends from non-retained, ramping holders), so 4096 MB sat idle (about 2 GB observed) while the descriptor/wasm growth waited (3745 MB, then 6578 MB for the 6144 MB wasm final) behind the session budget. Running the entry directly (no `capacity run --memory`) lets the grant ramp down and the build progressed past the descriptor stage.
   - The build takes 15 to 60 minutes cold and reads the live tree. Two full attempts failed from concurrent edits by other agents: `semio-plugin-instance-app` lost `📥️staging/📣️host-event-routing/🦀️.rs` mid-move to `🏁️close-maintenance` (fixed by that agent two minutes later), and `semio-framework-pack-json` / `norm-en1991` mutations were mid-refactor. The source-cut route exists to snapshot the tree and avoid this; hence fix 2.
   - Host oversubscription (16 GB, 7 running and up to 6 waiting grants from other sessions) delays every admission by minutes; the source-cut route additionally waits on the single graph slice worker slot.
4. While no dev server of mine was up, the acceptance harness (`run-forest-render` style vite on 6022, owned by another agent) served the same Process editor; it was verified in the built-in browser (see below). Port 6022 is shared with that harness, so a second server cannot bind while it is up.

## Browser verification (harness vite on http://127.0.0.1:6022/)

- HTTP 200 `text/html` (4191 bytes), tab title "semio · process · 3d".
- Editor loads, scene renders a wireframe Timber Beam on a grid; no console errors.
- Click selects the beam (highlighted); Inspection shows STOCK: ID beam, Label Timber Beam, Kind Box, Width 3, Depth 0.2, Height 0.3.
- Editing Width 3 to 2 shortens the beam live; History lists the "Resize stock" command.
- Example switch (Demo to Drilled Plate) loads and renders a plate with four holes; no console errors.

## State at report time

A source-cut launcher (`dev playground process3d react prototype --source-cut`, log `🗑️generated/dev-process3d-2026-12-04.log`) is running and waiting for the graph slice worker; it had not bound a port yet. Earlier attempts are kept as `🗑️generated/dev-process3d-2026-12-04-*.log`.

## Changes

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧫️fixtures/source-cut-schema.json`

## Test evidence

`repo test-file` on `🌱️birth/🧪️tests/🟦️.ts` (log `🗑️generated/birth-schema-test-2026-12-04.log`): 17 pass, 3 fail. The schema agreement test ("strict source-cut schema agrees with the request owner", which reads the extended fixture) passes. The 3 failures are 60 s test timeouts under host memory contention (Process React launch Rust generation, graph-free playground requests, fresh native root retry), not assertion failures.

## Open items

- The source-cut launcher is still in its graph slice read (round 2 restarted by concurrent edits) and has not bound a port. Port 6022 is currently held by the other agent's acceptance harness vite.
- Not changed, recommended: the capacity lender should let a retained parent grant fund its own child growth request, or `capacity run --memory` should not be used for long dev servers; the idle retained 2 GB made the 6.5 GB wasm final unadmittable on a 16 GB host.

## Coordinator follow-up (port policy and graph slice restarts)

- Port policy: the Process variant port comes from the manifest (`ports.react` = 6022, injected as `S_OS_PORT`) and the vite config sets `strictPort: true`. The framework's service (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🌐️service/🟦️.ts`) already fails fast for fixed ports and only walks to the next free port for non-fixed ones, so the matching change is a clear message, not a fallback port. Fixed: the three busy-port messages there (reuse, wrong play entry, occupied) are now bilingual en / de. The harness preview (`serve-6022.sh`) was not touched. A busy port therefore does not hang the launcher; it only matters at the final vite bind, after the build.
- Graph slice restarts: `🏗️build/🕸️graph/📥️load/🟦️.ts` already restarts a round only when a source fact the read observed changed (`facts-hold` check), treats idle changes separately (`graph-idle`), skips pinned paths, and seals after a bounded number of repair rounds (`repairRounds`). No unrelated-edit restart exists to remove, so I changed nothing there. The real delays are queueing: the graph slice pool has one slot, and every phase (`door.capacity`, slice worker, `run` reservation growth 512 to 3510 MB) waits behind other sessions' grants on the 16 GB host.
- Launch attempts after the first report (all logs in `🗑️generated/dev-process3d-2026-12-04-attempt*.log`): attempt 4 died when `🔬️test-file/🟦️.ts` (another agent, mid-edit) imported a missing `🗣️language/🚨️error` path, fixed by that agent within minutes; attempt 5 died when the graph service had no confirmed process for 60 s. Attempt 6 is PID 22815 (`--source-cut`), currently in the graph slice host-capacity wait.

## Later attempts (supervised plain route) and current blocker

- Root cause found for the parent-allowance failures: the component build needs 874 MiB, then 1647 MiB, for its local pass from the parent grant (`ParentComponentMemoryRequiredErrorV1`, `🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts`). The unwrapped launch grants 768 MB and `--memory=1024` is too small; `repo capacity run --memory=2048 -- repo ./📜️script.ts dev playground process3d react prototype` satisfies it and also leaves the 6.5 GB cargo-growth request admissible once other sessions release memory.
- Supervisor `dev-process3d-supervisor.sh` (this folder) relaunches that exact command (up to 12 times); builds resume from cached units. With it the component build reached 1478 of about 1500 units (attempt at 05:35 to 09:07), then failed on another agent's transient edit (`FRAMEWORK_FAULT_NOTICE_LABELS` array length 110 vs 111 in `🎠️kernel/📜️history`, fixed by its owner minutes later).
- Current blocker (host, not source): since about 09:20 every new process started from the repo tool cache (`.cache/b/t/m/bun/.../bun`, the rustup `cargo`) stalls at exec without output, while a byte-identical copy of bun outside the repo (scratchpad) starts in 0.7 s and a fresh `/bin/echo` copy inside the repo starts instantly. `codesign -dv` on the cached bun hangs too, and `syspolicyd` is restarting repeatedly (pid changes every few minutes), so the macOS exec policy check, not the repo tooling, is stalling those launches. Every `repo` command (including `repo capacity status`) is affected; the supervisor's current attempt is a `repo` door process stuck at about 800 KB RSS. Needs a host-level fix (let `syspolicyd` settle or reboot); I did not replace the cached bun (an atomic same-hash replacement did not help, so it was left as the identical copy).
- Not verified: my own dev server has not bound a port, so the browser checks listed above were done against the acceptance harness vite on 6022, not against my server.
