# 🚦️ Served run of generation3d on stack A (port 6018, en + de)

Written by reading, updated 23 Dec ~15:15. Of the commands below only the heap cap check (step 4b) has been run, against `about:blank`.

## What is live

| Item | State | Evidence |
| --- | --- | --- |
| Stack A (`apply-all.sh`) | applied 23 Dec 05:49 | `applied.stamp`, `../coordination-1222.md` |
| Stack A plus (many extension steps per guest turn, tessellate slice) | live 07:16 | loop in `🌊️flow/🧩️extensions/🕸️wasm/📥️request/🦀️.rs` |
| 13 a9 journeys (`a9-journeys-3d.patch`) | **already live** in `…/🧊️generation3d/🧱️solids/` | the patch reverse-applies in a dry run |
| Speed journeys `speed-open`, `speed-step` | **already live** in the main generation3d suite | the patch is now `applied/speed-journey-3d.patch` and reverse-applies in a dry run |
| Stacks B, C | not applied; B (38), C (68), D (69) pass `--check` on the live tree after g1-m14's 14:54/14:58 files | dry runs 15:1x |
| Crate splits (8 crates, brep extension in 3) | live; brep workspace and engine compile (d47573148e71, 959 crates) | parent session, 15:02 |
| `413-inference-pack` | applied 23 Dec 09:31 | `applied-413.stamp` |

**Do not apply either journey patch again.** `patch -p1 -F0 < …/speed-journey-3d.patch` would meet its own result.

The speed numbers are therefore **not** a baseline from before change 1 of `../speed-3d.md`. They are the "stack A plus" baseline, to compare B and C against.

## Before serving

| Need | Why | State by reading |
| --- | --- | --- |
| Lock files | A and the splits add manifest edges and packages | the parent refreshes them before publication; run step 1 only if `--locked` fails |
| brep and list extensions, procedural component: descriptors | checked-in `🧩️component/🔣️.json` is older than the source | stale, see below |
| Component wasm, renderer wasm, activation | journeys drive a served, activated variant | built by step 4; no activation below `.cache/b/p/m/browser/prototype/runtime/react/` |
| Component build of the current capture | step 2 and 4 build from it | the parent runs it after the hub check; wait for its word |
| Port 6018 free, swap | the Mac has 16 GB | at writing: no listener, swap 1.5 of 3 GB |

Operators the journeys wire that are **not** in the checked-in descriptors:

- brep: `curve.trim`, `curve.join`, `curve.extend`, `curve.split`, `intersect.sectionCurves`, `plane.construct`, `topology.edges`, `select.facesByDirection`, `solid.hole`, `solid.counterbore`
- list: `list.first`
- also the `radii` input of `solid.filletEdges`

All are registered in the live source. With a stale package, `section-split`, `corner-radii`, `holes` and `curve-edits` fail. That is not a product fault.

## Commands, in order (repo root, zsh or bash)

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END'
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype
G="$T/🗑️generated/served-a-3d"; mkdir -p "$G"

# 0. state (stop only serves you started)
repo serve list --json
lsof -nP -iTCP:6018 -sTCP:LISTEN
sysctl -n vm.swapusage; df -h .

# 1. locks, only if a --locked check fails (bridge-crates.py first only if another machine's crate is missing)
"$T/refresh-locks.sh" 30

# 1b. heap cap, the first thing to read: performance.memory.jsHeapSizeLimit must show the 1024 MB cap
"$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)" "$T/generation3d-next/heap-cap-check.ts"

# 2. descriptors (wasm builds). One run for both sessions: agree with 2D, who needs draw too
repo run workspace:components --output=stream -- describe flow-extension-bim flow-extension-brep flow-extension-draw flow-extension-list procedural --profile prototype

# 3. catalogue, after the descriptors are published
repo run @semio-tech/s-dev-composition:generate

# 4. terminal A: build, activate and serve; stays in the foreground, Ctrl-C stops it
S_OS_PORT=6018 repo ./📜️script.ts dev playground generation3d react prototype 2>&1 | tee "$G/serve.log"
```

- Wait for `[dev] serving generation3d … at http://127.0.0.1:6018`. Any other port means the root route overrode `S_OS_PORT`: use the printed origin below.
- Step 4 is the route `../coordination-1222.md` found usable (no workspace graph); `.claude/launch.json` has the same command with port 6018.
- `repo serve start @semio-tech/framework-os-dev:dev-generation3d-react-prototype --name=generation3d` then `repo serve wait generation3d --timeout=3600` is the supervised form. An earlier `serve-…` start spent its 900 s ready timeout in graph planning.
- `"$T/serve-when-complete.sh" generation3d "$G/build.log"` retries while modules are still replicating. It does not set the port itself; export `S_OS_PORT=6018` first.
- 2D's `SERVED-A.md` repackages with the `…:package` targets. `../generation2d-next/tests-a-answers.md` says those only publish packages and `describe` writes the descriptor pairs, so this file uses `describe`. Neither was run.
- If `describe` changed descriptors after a serve was already up, restart step 4.

### 4b. Heap cap on the served origin, before any journey

```sh
"$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)" "$T/generation3d-next/heap-cap-check.ts" http://127.0.0.1:6018
```

Expected: `jsHeapSizeLimit 1200000000 bytes (1144 MiB)`, exit 0 (what `about:blank` answered on 23 Dec; Chromium rounds the capped value). An uncapped Chromium answers about 4 GiB and the check exits 1: stop and do not run journeys.

## Run the journeys (terminal B)

One file per `repo test-file` call, so one browser at a time.

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END'
G="$T/🗑️generated/served-a-3d"
export SEMIO_TEST_SERVICE_ORIGIN=http://127.0.0.1:6018 SEMIO_TEST_FILE_OFFLOAD=never SEMIO_LANGUAGE=en
S='✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧱️solids/🧪️tests'
M='✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests'
run() { sysctl -n vm.swapusage; repo test-file -- "$2/$1/🟦️.ts" > "$G/$1.log" 2>&1; echo "$? $2/$1" >> "$G/verdicts.txt"; }

# laws without a browser
repo test-file -- "$S/🎬️solids/🟦️.test.ts"

# gate: stop here if it fails
run '🏔️mount' "$S"

# first upload journey alone; read its log before going on
run '🥚️extrude-ellipse' "$S"

# the other 12
for n in '🔗️solid-chain' '🍰️section-split' '🌈️sweep-arc' '🧭️corner-radii' '🕳️holes' '➰️curve-edits' '📏️curved-distance' '📦️step-composite' '🔁️linear-pattern' '⏹️cancel-long' '🕸️graph-gestures' '🛍️catalogue-measure'; do run "$n" "$S"; done

# speed, last, nothing else running on the machine
run '⏱️speed-open' "$M"
run '⏱️speed-step' "$M"
```

- **en and de**: each file declares one test per language (`generation3d <id> en`, `… de`), run one after the other, each with its own headless Chromium. No flag picks one language. `SEMIO_LANGUAGE` only sets the runner's own lines.
- **Port**: `repo test-file` has no port flag; the journey reads `SEMIO_TEST_SERVICE_ORIGIN`.
- **Heap cap: built in.** `launchBrowserV1` (`🦑️repo/…/🧪️testing/🌐️browser`) always adds `--js-flags=--max-old-space-size=1024`; no journey has run with it yet. The a9 and speed journeys launch through it (matrix runner `🧪️testing/🧮️matrix/🟦️.ts:109`); no 3D journey file launches a browser itself. No case is expected to need more than 1 GB of script heap (not measured; wasm memory is outside that heap).
- The dev server follows the shared worktree. If another worker's change lands mid-run, note the time and re-run the failed file.

### With receipts (optional)

`repo test-file` writes no journey receipts. `repo journeys` does, but it activates and uses the instance leased by **its own agent session**. It reuses the server of step 4 only if both terminals are the same session (export the same `SEMIO_AGENT=<name>` in both before step 4; not verified for the playground route). If it prints `starting this agent's serve instance`, abort: it is building a second server on another port.

```sh
J='✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d'
repo journeys "$J/🧱️solids/🔣️.json" --cases extrude-ellipse --offload never --receipts "$G/receipts-solids"
repo journeys "$J/🔣️.json" --cases speed-step --offload never --receipts "$G/receipts-main"
```

- One case per call: several files in one `test-file` call may run side by side.
- Separate `--receipts` folders are needed: both suites are app `generation3d`, have a case `mount`, and share the default folder `.cache/b/p/m/browser/prototype/runtime/react/generation3d/journeys/generation3d/`.
- A passed or product-failed receipt of the same source and publication is kept, not re-run. `--fresh` re-runs; `--retry-product` replays product failures.
- Flags that exist: `--all`, `--cases`, `--files`, `--offload auto|never|always`, `--keep`, `--receipts`, `--fresh`, `--retry-product`. Do not use `--keep` when it starts its own server: it then never returns.

## Read results

| Source | Says |
| --- | --- |
| `$G/verdicts.txt` | exit code per file; 0 means both languages passed |
| `$G/<name>.log` | bun pass/fail per `generation3d <id> en\|de`, phase progress lines, `semio-phase browserStartupMs`, the failing step with its reason in en and de |
| `<receipts>/<case>.receipt.json` | `status` passed/failed/cancelled, `attribution` product/transport/cancelled, `evidence`, `steps`, `errors`, `phases` |
| `<receipts>/plan.json` | all cases, receipt paths and the resume command |
| `$G/serve.log` | build and activation faults; `[rebuild-required]` or `differ from the built components` means a stale package |

Copy the two speed tables into a `.md` in the ticket, then delete `$G`.

## The 13 journeys (and the suite's `mount`)

All need: step 2 packages, activation, served origin. None needs a B or C patch **by reading**: each operator is registered in live source, `mod+o` is bound to the document picker, `.txt` is an import format, and the graph disconnect and move rows exist in `✏️node-graph-edit`. None has ever run.

"Rebuilt brep" = fails with the checked-in descriptor. The others have their operator ids in the old descriptor, but must still run the rebuilt component.

| Journey | Rebuilt brep required by id | Needs B or C? | How not to misread a failure on A |
| --- | --- | --- | --- |
| `mount` | no | no | serving, activation or stale package; read nothing else until green |
| `solid-chain` | no | no | 19 nodes must evaluate inside one 7.5 s verify step: a timeout with a status instead of a number is speed, not a wrong value |
| `section-split` | yes | no | unknown operator means stale brep |
| `extrude-ellipse` | no | no | smallest upload journey: a failure at upload or first read is likely shared by all upload journeys |
| `sweep-arc` | no | no | B `186` only steps the sweep; values come from A |
| `corner-radii` | yes (also list `radii` wiring) | no | edge indices 0, 3, 8 were read from source: a wrong volume may be a journey assumption |
| `holes` | yes, and list | no | face selection by direction is assumed; B `19x` not needed |
| `curve-edits` | yes | no | B `302` changes length outputs (`length`/`lengths`); the journey reads A's single `length` |
| `curved-distance` | no | no | |
| `step-composite` | no | no | exercises the STEP **operators** wired node to node. B `300`-`309` change editor file import/export, which it does not use. After B re-run it: `308`/`309` touch brep and the import command |
| `linear-pattern` | no | no | stepped patterns (`180`) are in A |
| `cancel-long` | no | no | needs the 6×6 `gridPattern` (stepped in A) to run long enough to see and click Cancel. "No cancellable running computation" can mean it was too fast, or too slow to reach the grid in 6.7 s. Cancel waits for the current instance's union |
| `graph-gestures` | no | no | keyboard only; B `306`/`b7` (authoring, clipboard) not used. Alt+ArrowRight is dispatched by script and needs the inspected node selected in the graph |
| `catalogue-measure` | no | no | no upload; relies on node ids `brep_prim3d_box_2`, `brep_measure_volume_2` |

Shared, unverified until a browser runs (list in `a9.md`): inspector output rows ending in the number, artifact rows `n:<id>`, slider keys, Ctrl/Cmd+Z per step, one number for a compound volume, and that 5.5-8.5 s per step is enough. No 3D journey has used the `.txt` upload of a whole document before. Read a failure in this order: stale package, step timeout (speed; stack C), journey assumption, product fault. A memory-grant refusal is a quote problem first (`GRANTS.md`; quotes unmeasured).

## Speed baseline

| Row | Needs | Caveat on A, from the applied code |
| --- | --- | --- |
| `speed-open` | A packages (brep mesh operators), activation | each wait gives up after 3.8 s (two waits). The earlier first evaluation of this example took about 25 s (older build): expect `settled / eingeschwungen: false` and partial totals |
| `speed-step` | same | three 3.8 s waits before it selects `amount`. If the first evaluation is still running then, the step's table includes it. Use the numbers only if `settled` is true and the request count fits one change (about 4 evaluate + 1 tessellate, plus announced calls) |

- The table goes to stderr, so it should be in `$G/⏱️speed-*.log`. If a passing run's log has no `stage  count  totalMs` table, report that; do not invent numbers.
- A pass only means the steps ran, not that anything settled.
- Run each twice and keep both tables; record swap and what else ran.
- Stack C changes these numbers; B without the step loop would raise turn counts, and the loop is already live.
