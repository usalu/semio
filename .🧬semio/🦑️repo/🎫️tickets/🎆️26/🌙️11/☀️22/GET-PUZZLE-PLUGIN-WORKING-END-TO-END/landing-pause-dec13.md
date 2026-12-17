# Landing pause, 13 December, from 02:40

The official browser build (`off13-build.log`, `repo run @semio-tech/puzzle-plugin:wasm`) reads the LIVE sources. A source saved after its start makes it fail at the end with a concurrent-edit error.

- Until this file says "LIFTED": save nothing below `✏️s/`, `🧰️framework/`, `🌎️hub/` (tests, fixtures and lock files included).
- Copies, checks and tests below the ticket folder go on as usual.
- Every part gets ready as a script (base md5 first, then one save per file), so all of them land together afterwards: 3D engine and mount, shared index crate, 2D engine and mount, 3D import fix, 5D split.

State: LIFTED (07:09, see the last entry)

## Memory rule while the official build runs (03:11)

The memory guard stopped m5d12-12 at the swap limit because too many runs shared the machine. Until this file says LIFTED:

- The official build comes first and is never slowed by a test.
- At most TWO test or check runs beside it, over all agents, in this order: im12-3d-15, m5d12-13, ck13-10 and em12c-16, 3D on the shared index crate, eng13-3d, the rest.
- At most ONE queued or running run per agent. Look at `repo capacity status` before starting one.
- As soon as `Generating browser bindings` or `wasm-bindgen` shows up in `off13-build.log`: start nothing new until that step is over.

### Stricter from 03:21

At 03:17 the memory guard stopped a step of the official build itself (`@semio-tech/framework-rs:generate`: 2276 MB used, 1075 MB reserved). The build repeats it. Until `off13-build.log` shows `framework-rs:generate` with a check mark:

- Only im12-3d-15 and m5d12-13 run beside it. When they end, NOTHING moves up.
- Every other queued run (m3d13-c8, eng13-3d-9, ck13-11, em12c-16) is cancelled by its owner and starts again on the coordinator's go.

### Correction, 03:25

The first official run (`off13-build.log`) failed for good: `@semio-tech/framework-rs:generate` was ended in BOTH passes (about 03:08 and at 03:17), and the tool repeats only once. It was stopped at 03:24. `official-13b.sh` now runs that step alone first (`off13b-generate.log`), then the whole package (`off13b-build.log`). Read those two logs instead of the old one. The pause and the stricter memory rule hold until `off13b-generate.log` ends with `exit 0`; the landing pause holds until this file says LIFTED.

### 03:34

`@semio-tech/framework-rs:generate` is through (exit 0). `off13b-build.log` is now the whole package. The "stricter" rule is over, the memory rule holds: two runs beside the official build (now m3d13-t22 and m5d12-14, then ck13-11 with em12c-16, then diag16-5), one per agent. 5D gives way below 1500 MB of free swap, 3D below 1000 MB. Nothing new while it generates browser bindings. State of the landing pause: PAUSED.

### 03:57

The official build now compiles the browser core, and free swap was down to 1.2 GB. From here until `off13b-build.log` ends with `exit 0`: only em12c-16 runs beside it. Everyone else waits (eng13-2d-5 was stopped by the coordinator, sel5d13-c1 and m5d12-15 don't start). Reading and writing code goes on.

### 06:31

The official build has ended (cancelled by the guard in its last step; the core was finished separately). The memory rule "only em12c-16" is over: em12c-16 and m5d12-15 run now, the browser check beside them. At most two cargo runs at a time.

The pause for product sources STAYS until the first browser look is done, because the served core is built from the present sources. The coordinator writes "LIFTED" here afterwards.

### 07:09: LIFTED

The first browser look is done (2D Concrete Forest painted). The viewers are served from the separate package `🗑️generated/browser-linked-13b/package`, which no source change invalidates. Product sources may be saved again.

Order: af26b3c0f1bd5cac6 lands `ready/land-all-dec13.sh` steps 1, 2, 3, 3b, 4 and 7. Steps 5 and 6 (2D) wait for a green 2D run. Nobody else saves files of those steps meanwhile. Editor activations (`framework-os-dev:activate-puzzleNd-react-prototype`) start only after the landing: they read the live sources.
