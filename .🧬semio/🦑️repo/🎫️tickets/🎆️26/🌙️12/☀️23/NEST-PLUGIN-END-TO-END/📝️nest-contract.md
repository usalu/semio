# 🪺️ Nest: shared contract for all sessions

Ticket `26/12/23/NEST-PLUGIN-END-TO-END`. Read `AGENTS.md` at the root first; it binds everyone. Closest template: `✏️s/🔌️plugins/🀄️wfc` (2D and 3D artifacts, resumable solver job, live preview, pins). Copy its structure, not its domain. For loading geometry also read `📐️cad`, `🧩️puzzle`, `🏭️process`.

## Names and layout

| What | Value |
| --- | --- |
| Plugin | `nest`, `✏️s/🔌️plugins/🪺️nest` |
| 2D artifact | `s.nest.nest2d`, `🗿️artifacts/◻️2d`, extension `nest2d`, crates `semio-s-artifact-nest-2d*` |
| 3D artifact | `s.nest.nest3d`, `🗿️artifacts/🧊️3d`, extension `nest3d`, crates `semio-s-artifact-nest-3d*` |
| Inferences | `s.nest.nest2d.solve`, `s.nest.nest3d.solve` |
| Engine crates | `semio-s-plugin-nest-foundation` (`⚙️engine/🏛️foundation`), `-planar` (`⚙️engine/◻️planar`), `-spatial` (`⚙️engine/🧊️spatial`), facade `semio-s-plugin-nest-engine` (`⚙️engine`) |
| Composition | `🌎️hub/🧩️compositions/🪺️nest` |
| Play variants | `nest2d`, `nest3d` in `✏️s/🧑‍💻dev/🎭️variants/🪺️nest` |

Units: millimetres, kilograms, degrees in documents (radians inside engines). Labels in English and German, no default language.

## Decisions

1. **The layout is document content.** The document holds the problem (parts, stock, rules) and `placements`. It never holds solver internals.
2. **A run is live and transient.** It streams its current layout, best layout and metrics as a preview. Nothing reaches history until accept, which emits ONE `set-placements` mutation, so one undo restores the prior layout. Cancel leaves the document alone; the user can also accept the best layout so far.
3. **User edits win over the solver.** During a run the user can drag, rotate, pin, unpin, remove or add a part. The run is not restarted: the engine takes the edit through `amend` and continues around it. Dragged parts are immovable obstacles while held. Dropping emits `move-placements` (a list, so group moves are one history entry), and pins the part if the "pin on drop" option is on (default on). The design is in `📝️live-amend-research.md`; its framework change belongs to an agent of the main session.
4. **Pins are hard constraints.** A solver never moves a pinned part. If pins overlap each other or leave the stock, report it as a named conflict and still nest the rest.
5. **Deterministic.** Same problem, seed, amendments and work units give the same layout, on native and wasm, with any thread count. Work budgets count units; wall-clock only decides when to yield.
6. **Never publish an invalid layout as best.** Every best layout passes an exact f64 validity check independent of the fast collision path.
7. **No runtime dependency on external libraries.** Third-party libraries are test oracles only.

## Engine API (planar; spatial mirrors it with `Spatial*`)

```rust
pub struct InstanceId { pub part: u32, pub copy: u32 }
pub struct StockId { pub stock: u32, pub copy: u32 }
pub enum Hold { Free, Pinned, Dragged }
pub struct PlanarPose { pub x: f64, pub y: f64, pub angle: f64, pub mirrored: bool }
pub struct PlanarPlacement { pub instance: InstanceId, pub stock: StockId, pub pose: PlanarPose, pub hold: Hold }

pub enum Amendment<Pose> {
    Drag { instance: InstanceId, stock: StockId, pose: Pose },
    Drop { instance: InstanceId, stock: StockId, pose: Pose, pin: bool },
    Pin(InstanceId), Unpin(InstanceId), Unplace(InstanceId), Restore(InstanceId),
}
pub enum Advance { Working, Improved, Exhausted }

impl PlanarNester {
    pub fn new(problem: PlanarProblem, warm: &[PlanarPlacement], seed: u64) -> Result<Self, NestRefusal>;
    pub fn step(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Advance;
    pub fn amend(&mut self, amendment: Amendment<PlanarPose>) -> Result<(), NestRefusal>;
    pub fn replace_problem(&mut self, problem: PlanarProblem, mapping: ProblemMapping) -> Result<(), NestRefusal>; // parts, stock or rules changed mid-run
    pub fn live(&self) -> LiveLayout<'_, PlanarPlacement>;   // current layout, may overlap mid-search
    pub fn best(&self) -> &Layout<PlanarPlacement>;          // always valid
    pub fn metrics(&self) -> NestMetrics;
    pub fn encode(&self) -> Vec<u8>;                         // checkpoint
    pub fn restore(problem: PlanarProblem, bytes: &[u8]) -> Result<Self, NestRefusal>;
}
pub fn verify(problem: &PlanarProblem, layout: &[PlanarPlacement]) -> Vec<Violation>;
pub fn nearest_valid(problem: &PlanarProblem, layout: &[PlanarPlacement], moved: PlanarPlacement) -> Option<PlanarPose>; // snap while dragging
```

`NestMetrics`: utilization, used stock count, used length or height, placed and unplaced counts, live overlap, phase, iterations, work units, improvement history (bounded). `Violation` and `NestRefusal` name the instances involved.

Engines know nothing of artifacts, jobs or UI. The artifact wraps the nester in the framework's `InteractiveJob` (see `🀄️wfc/⚙️engine/💼️job` and the `fill` tool).

## 2D features

- Parts: outline with holes, lines and arcs/curves (flattened conservatively to a tolerance), quantity, minimum quality grade, priority, value, allowed rotations (none, step, list, free), mirroring, grain direction, material and thickness, own spacing, allowed stock, group (keep together), label.
- Stock: rectangle or irregular sheet with holes, defects and quality zones, quantity, cost, material, thickness, grain, remnant flag, margin per side.
- Rules: spacing, kerf, objective (minimise strip length, sheets, cost, or maximise value), part-in-hole nesting, common-line cutting, guillotine mode for rectangles, start corner, time or work limit, seed.
- Solver: fast constructive start (first valid layout in milliseconds), then overlap-minimising local search with guided weights and compression; multi-sheet assignment; parallel portfolio on native with a deterministic reduction.
- Results: utilisation, reusable remnants, cut length, pierce count, cut order.
- IO: SVG and DXF import and export, CSV part list, JSON and text report.

## 3D features

- Parts: box or triangle mesh, quantity, priority, value, mass, centre of mass, orientation policy (fixed, upright, 90 degree set, list, free), stackable, maximum load, fragile, group, clearance, allowed containers.
- Containers: box, cylinder or mesh, with obstacles, quantity, cost, maximum mass, wall clearance, loading side.
- Rules: clearance, objective (minimise height, containers or cost, or maximise value), minimum support ratio, gravity on or off (off for additive manufacturing), balance limits, last-in first-out unload order, no interlocking, part-in-cavity, work limit, seed.
- Solver: extreme-point or maximal-space start for boxes, multi-resolution voxel or height-field start for meshes, then overlap-minimising search with compaction; exact mesh verification.
- Results: fill rate, height, centre of mass, support and load report, loading sequence.
- IO: STL and OBJ import, STL, OBJ and 3MF export, CSV packing list, JSON report. Reuse `🗄️stdio` codecs where they exist.

## Editor (both artifacts)

- Windows: layout (2D canvas or 3D viewport, the main one), parts, stock, report. Panels: artifact, inspection.
- Tools: nest (start, pause, resume, step, cancel, accept best), move/rotate drag with live collision and snapping, pin/unpin, add part, add stock, measure.
- Utilities and commands: compact, align, distribute, rotate 90, mirror, unplace, fill remaining, clear unpinned, duplicate, pin all, unpin all. Keyboard access for all of them.
- Live state: utilisation, phase, improvement chart, overlap colouring, pinned and held parts distinguishable without colour alone.
- Multi-user: presence shows held parts. Every durable change is an event mutation with an exact inverse.
- Every command, tool and inference is reachable through MCP.

## Speed targets (Apple M4, release, single thread unless noted)

| Case | Target |
| --- | --- |
| First valid 2D layout, 100 irregular parts | under 20 ms |
| 2D collision query against 1000 placed parts | under 5 µs |
| 2D within 2% of published best on ESICUP `swim`, `shirts`, `trousers` | 60 s |
| First valid 3D layout, 200 boxes | under 10 ms |
| First valid 3D layout, 50 meshes of 5k triangles | under 500 ms |
| Amendment to next live frame | under 16 ms |

Report measured numbers. A missed target is reported as missed, never adjusted.

## Ownership (one writer per path)

| Session | Paths |
| --- | --- |
| `nest-planar` | `🪺️nest/Cargo.toml`, `🪺️nest/⚙️engine` except `🧊️spatial` |
| `nest-spatial` | `🪺️nest/⚙️engine/🧊️spatial` |
| `nest-artifact-2d` | `🪺️nest/🗿️artifacts/◻️2d` |
| `nest-artifact-3d` | `🪺️nest/🗿️artifacts/🧊️3d` |
| main session (agent) | `⏯️tool-run` in the framework and in the os plugin module, its declaration, and puzzle's implementers of the changed trait |
| `nest-integration` | everything outside `🪺️nest`, except the row above, plus `🪺️nest/🏭️bridge`, `📦️packages`, `🎮️commands`, `🧪️tests`, `README.md` |

Need a change in another path? Message its session with the exact request. Other teams edit this checkout too: never revert, stash, reset, clean, commit or branch; never delete files you did not make.

## Working rules

- Compile and test through `repo` or its MCP tools, on fleet workers where they accept it (`fleet_run_cargo_check`, `fleet_run_test_file`, `fleet_run_typecheck`). This Mac has 16 GB and other sessions, so run at most one local Rust build per session. If the fleet refuses twice, use `repo cargo --store=shared` locally; if that also fails, use plain `cargo` with the shared target. Report friction once with `blocker_report` and go on.
- Sonnet 5.6 agents implement, Haiku 5.5 agents explore and audit. Give each agent its own files.
- Test first. Language-neutral JSON fixtures, a third-party oracle for each feature family, property tests for validity, determinism, pins and undo.
- Paths stay under 256 characters. Hand-written sources, no migration scripts, no stubs or placeholders passed off as finished.
- Reports go to this ticket folder as `📝️<session>-report.md`: what works, evidence (command and result), measured speed, what is missing.

## Building on this Mac (shared with the Remodel sessions, in force from 21:30)

This Mac has 16 GB and everything was waiting for memory. These rules replace "one local Rust build per session".

1. Try the fleet first (`repo fleet run cargo check|test-file|typecheck --on=any ...`).
2. A local compile that includes framework crates runs under the shared lock, one at a time for all Nest and Remodel sessions:
   `/usr/bin/lockf -k "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock" <command>`
   Hold it for the compile only (`--no-run` for tests), then run the tests after releasing it. Never delete the lock file.
3. The Remodel browser build goes first. Start no such compile until the main session says the queue is open. Write code, fixtures and tests meanwhile.
4. The engine crates have no framework dependencies: compile them outside the lock with `-j 2`, one build at a time across both engines, under `/usr/bin/lockf -k "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/engine.lock" <command>`.
5. Do not queue the same command twice. Several `cargo update --workspace` calls have waited for minutes: stop your own duplicates and let one agent per session do builds.
6. Only stop processes your own session started. Each session's idle `semio` MCP server (`repo dev mcp stdio os ...`, a child of your own `claude` process) reserves 338 MB. Stop yours unless you are using its tools: check that its parent is your session's `claude` process, then `kill` it. Keep `repo mcp`.
7. Never wait for capacity while holding a lock. If a locked build has not started compiling after two minutes, stop it and release the lock.
8. Build without the fleet cache: `export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_OFFLOAD=never` before every `repo cargo`, and pass `--parallelism=4`. Measured at 00:10: each crate waited over a minute on the overloaded fleet server and compiled nothing meanwhile (302 crates in 70 minutes at a load of 1.5). The local unit cache stays on.
9. Every nest build that includes framework crates goes through `nest-locked.sh <cargo args>` in this folder. It queues the nest builds among themselves, so only one ever waits on the lock shared with Remodel. Never call `build.lock` directly. The nest2d artifact has priority: the others start a build only when it has none waiting.
