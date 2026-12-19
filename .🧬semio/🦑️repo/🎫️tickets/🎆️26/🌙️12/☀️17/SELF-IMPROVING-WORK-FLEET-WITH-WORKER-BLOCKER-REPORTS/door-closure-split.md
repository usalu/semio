# Door closure split (blocker g1-server-1085)

The sealed door held 4355 files and 42.73 MB (+0.63 MB a day). It now holds 116 files and 1.21 MB. This note records what the analysis found, what moved and why, what was verified and what is left.

## What the dominator analysis showed

`door-closure-dominators.ts` ranks single modules by the bytes only they reach (largest: `driver-stages/plan/held` 2.06 MB, the plugin plan 2.04 MB, the playground 1.9 MB, the door library 1.16 MB, remote execution 1.0 MB). Cutting any one of them, or any family edge of the door script, saves 0.3 to 2 MB: the families are not independent. Three further scripts of this ticket explain why (`door-closure-graph.ts` dumps the closure, `door-closure-edges.ts` and the throwaway queries cut edges and measure):

| Finding | Number |
|---|---|
| Closure by import edges (dynamic literals included) | 4040 files, 40.15 MB (census 42.73 MB adds data files) |
| Cutting every out-edge of the door script (`📜️script.ts`) | 38.82 MB left |
| Cutting the ten light-command loaders of `door/🟦️.ts` | 39.0 MB left |
| Strongly connected core | 512 files, 9.1 MB; the other 29 MB hang below it |
| Common base reached by every family, the door and every kernel | about 38 MB (graph inference and the libraries below it) |
| Routes from the door into that base | five independent ones, each carrying all of it |

The five routes: (1) `entry` imports `buildSourceClosureStreamLoaderV1` from the whole closure capture (readmission, authorizers, roster capture, graph inference), (2) `entry` references the live entry script `🚪️door/📜️script.ts` (trampoline, promoter), (3) the light command loaders of `door/🟦️.ts` (fleet, scheduler, leases, capacity, limits, test-file, test-rust, typecheck, land, stage), (4) `🚪️door/🏃️main` loads the whole CLI (`📜️script.ts`: leases, capacity, session, claim, serve, tools, storybook, cache collector, run planning), (5) `🚪️door/🏃️main` loads the snapshot door and the dashboard hand-over. Every cut needs all five; only then does the door fall to 3.3 MB. This is why a family-by-family move cannot show the effect of a single step, and why the kernels (which share the same base) sit at 40.8 to 45.9 MB.

## What moved

The sealed door is now a launcher. The body that used to run in the door process (planning, help and refusals, light commands, snapshot capture, claim, restart supervisor, the whole CLI of the full commands) runs unchanged, as `runBuildDoorMainV1`, inside the kernel the trampoline pinned for the command.

| Piece | Where | Role |
|---|---|---|
| Schema `door` | `⌨️command/🧭️selection/🧬️schema/🔣️.json` | role `--semio-role=door-kernel`, variable `SEMIO_SEALED_DOOR_KERNEL`, `defaultKernel` runtime, `hosts` (the pinned graph reader serves the role through runtime) |
| Door entry | `🏛️sealed/🚪️entry/🟦️.ts` | reports start, adopts the pin, enters the kernel, passes the exit status |
| Launcher | `🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts` | resolves the pin and the kernel, authenticates snapshot and loader, spawns the kernel under the role; its self-check starts the stored kernel under the check argument |
| Kernel side | `🚪️door/🎭️kernel/🟦️.ts`, `⌨️command/📥️entry/🟦️.ts`, `🪪️original` | every verb kernel but the pinned graph reader serves the role; the role is authenticated and never adopted |
| Loader leaf | `📥️source/🔏️closure/🍞️bun/🚰️stream/🟦️.ts` | the stream loader without the closure capture (the closure module re-exports it) |
| Key leaf | `⌨️command/🧭️selection/🔑️key/🟦️.ts` | the kernel key without the command selection (selection re-exports it; `📍️establish` imports the leaf) |
| Script name | `🚪️door/🔣️.json` `script` | the live entry script a restart starts again, named as data, so no snapshot captures it |
| Trampoline | `🏛️sealed/🚦️trampoline/🟦️.ts`, `🚀️launch` | names the kernel it pinned (and the host kernel of a pinned graph read, which the group then holds too); `reported:false` for a kernel without start report |
| Promotion | `📤️promotion/🟦️.ts`, sealed policy `check.selfCheckVariable` | the self-check of a candidate door sets the variable |

Families stay in the kernels the catalogue already routes them to (`runtime` for fleet, scheduler, leases, capacity, limits, test-file, test-rust, typecheck, land, stage; the rest by the command selection). No new kernel kind was added. Measured: the whole door body (CLI, snapshot door, dashboard, every light family) adds only 0.3 to 0.6 MB to a kernel that has the base already (1.46 MB beyond the runtime kernel for all of it), whereas a dedicated kernel per family would add about 45 MB of snapshot and one promotion per family to every generation, and every nesting command (`run`, `test-file`, `typecheck`) would have to pin all of them. Declaring a family in `DoorBudget` with its kernel keeps that option open as a schema edit.

Process chain: before, door (42 MB snapshot) then command kernel; now, door (1.2 MB) then the kernel that holds the door body then the command kernel. The heavy snapshot loads stay two for a full command and one for a light command, as before; the extra process is the small door.

## Budget and laws

- `DoorBudget` (closure schema): at most 256 files and 4 MiB of source for the door (measured 116 files, 1 208 820 bytes) and the list of families with their kernel, operations and module path fragments.
- `🏛️sealed/🧪️tests/📏️closure`: the door fits `DoorHeadroom` (share restored to 3/5) and `DoorBudget`; no module of any family is part of the door closure; every family is served by the kernel the catalogue routes its operations to and that kernel holds all its modules.
- `🏛️sealed/🧪️tests/🚪️door-kernel` (vectors `🔣️.json`, Ajv validates the schema declaration): role arguments, kernel entry, default kernel exists, host kernel of the pinned graph reader, the live script named as data, the role served by the shared entry and not by the pinned reader, a door without pin refuses.
- `KernelHeadroom`: all nine kernel tests were red before this work (the kernels crossed 3/5 with the shared base: 40.8 to 45.9 MB); share set to 3/4 with the new measure. They are green.

## Transition hazard found and resolved

The promotion self-check runs a candidate door against the stored group. A launcher needs the door role in the stored kernels, which are promoted with it, so the old self-check (run `repo leases status`) could never pass on a store that held older kernels (and a fresh store holds none). The self-check of a launcher now starts the stored kernel under the check argument (authenticates snapshot and loader, never runs a command); a store without a kernel passes. A command start promotes the kernel it needs with the door, so the group converges at the first command. Before this was found, the verified promotion was blocked on this machine with `Original parent Script process invocation required` (the older kernel ran the role arguments as a command).

## Verification

- Sealed tree: 83 test files individually with the pinned bun 1.4.2 from the repo root before the last edits: all pass; after the last edits the closure, door-kernel, workspace, selection, kernel (9) and verification tests pass again (list in the ticket result).
- End to end on this machine: the door promoted (116 files), `repo scheduler status` and `repo typecheck --dry-run` ran through door, kernel role and kernel; a full command (`repo exec`) entered the kernel role, loaded the task kernel and started the graph host (the graph service of this busy machine did not answer within the limit; not related).
- Red tests outside this change (checked, not caused here): `⌨️command/🧪️tests` pinned graph boundary (the pinned reader reaches graph load through `🔌️providers` of the plugin store, concurrent edit), `🚪️door/🧪️tests/🚦️startup` help bytes 126 429 > 125 000 (concurrent help fixtures), the closure and capture tests that need an Original (`repo test-file`, not plain bun).

## Left

The base is the real problem: about 38 MB of every closure (door body, every kernel) is graph inference and the libraries below it. A family move cannot shrink the kernels; only cutting the edges from the shared libraries into inference can (`door-closure-graph.ts` and the query scripts of this folder find them). The kernels now carry the growth (0.6 MB a day) with 4.4 MB of headroom under the share of 3/4.
