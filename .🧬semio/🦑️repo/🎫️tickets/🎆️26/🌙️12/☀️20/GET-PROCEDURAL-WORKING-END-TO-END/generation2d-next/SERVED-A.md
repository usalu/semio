# 🚦️ Served run of generation2d on stack A (port 6021, en + de)

Written by reading only. No command below has been run.

## What is live

| Set | State | Evidence |
| --- | --- | --- |
| Stack A (`apply-all.sh`, includes `2d:19-journeys-operators`) | applied 23 Dec 05:49 | `generation3d-next/applied.stamp` |
| `c0-speed-baseline` (listed in stack C) | applied on its own | in `generation2d-next/applied/` |
| `200-curve-tests-compile`, `speed-journey-3d` | applied on their own | in `generation3d-next/applied/` |
| Stack B (`apply-b.sh`), rest of stack C (`apply-c.sh`) | not applied | no `applied-b.stamp`/`applied-c.stamp`; no listed patch reverse-applies in a dry run |

## Before serving

| Need | Why | State by reading |
| --- | --- | --- |
| Lock files | A adds manifest edges (apply-all follow-up 1) | not verifiable without cargo |
| Draw and list extensions repackaged | new operators, `draw.io.scene`, `readScene` | checked-in `🧩️component/🔣️.json` dated 20 Dec, older than the apply |
| Procedural component + descriptor | new commands (16, 17) | hub `🌀️procedural/🧩️component/🔣️.json` dated 21 Dec: stale |
| Canvas/renderer wasm | apply-all follow-up 4; c0 counters need the rebuild | - |
| Activation | journeys drive a served, activated variant | no directory below `.cache/b/p/m/browser/prototype/runtime/react/` |
| Drawing record-spec JSON, `.pack.semio` fixtures | native laws only | not needed to serve |
| Port 6021 free, swap | | 6021 had no listener; swap 1.5 of 3 GiB used |

Rebuilt-parts letters in the tables: **G** generation2d (procedural component, descriptor), **D** draw extension, **L** list extension.

## Commands, in order (repo root, zsh or bash)

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END'
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype
G="$T/🗑️generated/served-a"; mkdir -p "$G"

# 0. state
repo serve list --json
lsof -nP -iTCP:6021 -sTCP:LISTEN
sysctl -n vm.swapusage; df -h .

# 1. locks (as apply-all says; bridge-crates.py first only if a crate of another machine is missing)
"$T/refresh-locks.sh" 30

# 2. repackage the two extensions and regenerate the catalogue
repo run workspace:components --output=stream -- describe flow-extension-bim flow-extension-brep flow-extension-draw flow-extension-list procedural --profile prototype

# 3. build, activate and serve on 6021: after generation3d (6018) prints "[dev] serving"; own terminal, stays in the foreground
S_OS_PORT=6021 "$T/start-build.sh" generation2d "$G/build.log"
# the build and server output is in "$G/build.log.run.<attempt>"; wait there for "[dev] serving generation2d … at http://127.0.0.1:6021"
repo run @semio-tech/s-dev-composition:generate  # once the component and descriptor are published
```

`start-build.sh` runs `repo ./📜️script.ts dev playground generation2d react prototype` (exporting `SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_REPO_SELF_REINSTALL=off SEMIO_OFFLOAD=never`) and retries. Set `S_OS_PORT=6021` so a `6018` left in the shell cannot win.

| Shared with the 3D build | Built or made anew for 2D |
| --- | --- |
| Component closure of `procedural` (both playground rows name the same plugin): staged modules are per profile, not per variant. A module is rebuilt only if its publication is incomplete or its sources moved since | Session `session-generation2d`, generated-input scan |
| Renderer engine and browser support (per profile; both rows declare no engines), shared Cargo store | Activation and runtime below `.cache/b/p/m/browser/prototype/runtime/react/generation2d` |
| Frozen source snapshot and skipped lock updates, while `$T/🗑️generated/snapshot-taken` exists | The dev server on 6021 |

- **Snapshot marker is one per ticket, not per variant.** If steps 1 or 2, or a fix, changed files after the 3D run froze its snapshot, delete `$T/🗑️generated/snapshot-taken` first (only when no `start-build.sh` is still building).
- **`start-build.sh` runs `repo service host stop` before every attempt** and updates locks and bridged crates when there is no marker. Whether that stop disturbs the running 3D server is not verified: check 6018 afterwards. The `repo ./📜️script.ts …` line above, run directly with the same variables, does none of this (no retries).
- Stop: end the process `lsof -nP -iTCP:6021 -sTCP:LISTEN` names; Ctrl-C on the script may not reach its background child (by reading).
- The target `@semio-tech/framework-os-dev:dev-generation2d-react-prototype` exists: the graph names these `dev-{variant}-{renderer}-{profile}` (`🕸️graph/📸️snapshot/🎯️source/🧬️generated/🔣️.json`, emitted by `📥️inference/🎮️playground-targets`). It activates through its dependencies and runs `serve`, not `dev playground`; supervised form: `repo serve start <target> --name=generation2d`, `repo serve wait generation2d --timeout=3600`, `repo serve stop generation2d`.

### 4. Heap limit, once, on the first served run (before the journeys)

```sh
mkdir -p "$G/heap"
cat > "$G/heap/📜️script.ts" <<EOF
import { browserLaunchOptionsV1, launchBrowserV1 } from "$PWD/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const browser = await launchBrowserV1(browserLaunchOptionsV1());
try {
  const page = await browser.newPage();
  await page.goto("http://127.0.0.1:6021/");
  console.log("jsHeapSizeLimit", await page.evaluate(() => (performance as any).memory.jsHeapSizeLimit));
} finally { await browser.close(); }
EOF
repo "$G/heap/📜️script.ts" | tee "$G/heap-limit.txt"
```

Note the number here: **measured `jsHeapSizeLimit`: not yet run**. With the 1024 MiB cap expect roughly 1.1e9 bytes (Chromium may round it); 2e9 or more means the cap is not applied: do not start the loop.

## Journeys

```sh
export SEMIO_TEST_SERVICE_ORIGIN=http://127.0.0.1:6021 SEMIO_TEST_FILE_OFFLOAD=never SEMIO_LANGUAGE=en
J='✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests'
run() { sysctl -n vm.swapusage; repo test-file -- "$J/$1/🟦️.ts" > "$G/$1.log" 2>&1; echo "$? $1" >> "$G/verdicts.txt"; }

# laws without a browser
repo test-file -- "$J/🧮️operators/🟦️.test.ts"

# gate: stop here if mount or examples fail
for n in '🏔️mount' '📚️examples'; do run "$n"; done

# the other 2D journeys (11)
for n in '✏️edit' '📤️export' '↩️undo-redo' '🏗️build' '🧬️generate' '🌈️gradient-page' '📐️gradient-cad' '🔌️empty-export' '🛤️operators-path' '⭐️operators-star' '🔄️operators-pivot'; do run "$n"; done

# the 34 rows of 19
for n in '👁️preview-shapes-1' '👁️preview-shapes-2' '👁️preview-paths-1' '👁️preview-sources-1' '👁️preview-path-edit-1' '👁️preview-path-grow-1' '👁️preview-path-measure-1' '👁️preview-style-1' '👁️preview-paint-1' '👁️preview-transform-1' '👁️preview-transform-2' '👁️preview-transform-3' '👁️preview-array-1' '👁️preview-inspect-1' '👁️preview-inspect-2' '👁️preview-export-operators-1' '👁️preview-two-1' '👁️preview-two-2' '👁️preview-two-3' '👁️preview-two-4' '👁️preview-two-5' '👁️preview-two-6' '👁️preview-list-1' '👁️preview-list-2' '👁️preview-list-3' '👁️preview-group-name' '👯️duplicate' '📦️group' '🔀️reconnect' '📋️copy-paste' '🗻️large-document' '🗂️export-formats' '📥️import-svg' '📥️import-dxf'; do run "$n"; done

# c0 speed, last
export SEMIO_SPEED_TABLE="$PWD/$T/generation2d-next/c0-speed-table.md"
run '🏎️speed'        # SEMIO_SPEED_SIZES=6 limits the sizes
repo test-file -- '🧰️framework/🔨️modules/🎭️actor/🩺️diagnostics/🧪️tests/🧮️counters/🟦️.test.ts'
```

- **en and de**: every journey file declares one test per language (`JOURNEY_POLICY_V1.languages`); `SEMIO_LANGUAGE` only sets the command's own lines. The speed script is a measurement and is not bilingual by this mechanism.
- **One browser at a time**: one file per `repo test-file` call; the two language tests run one after the other, each with its own headless Chromium. Do not start two loops.
- **Heap cap: built in.** `launchBrowserV1` (`🦑️repo/…/🧪️testing/🌐️browser`) adds `--js-flags=--max-old-space-size=1024` (policy `scriptHeapMegabytes`). All 47 browser journeys above launch through it (`osDevJourneyTestsV1` → matrix runner `🧪️testing/🧮️matrix/🟦️.ts:109`), and so does `🏎️speed` directly; no 2D journey file launches a browser another way. It bounds script heap only, not wasm memory: still stop the loop if swap keeps growing.
- `$T/🗑️generated/served-a` holds logs; delete it when the ticket is done.
- Do not use `repo journeys <suite> --all` for this: it activates its own instance (not 6021) and hands all files to one `test-file` call. To re-run single cases that way: `repo journeys '✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json' --cases <ids> --offload never`.
- The dev server serves workspace sources from the capture it was started on (snapshot plugin); only `🤖️generated` comes from the live tree. A later live edit does not reach a served run: to include one, derive a new capture.

## The 34 rows of 19-journeys-operators

"yes" = by reading, every feature the row uses is in the live tree; none waits for a B or C patch. It does not mean the row has ever passed.

| # | Journey (row) | Operators added | Rebuilt parts | Passes on A alone? | If it fails on A, note |
| --- | --- | --- | --- | --- | --- |
| 1 | `preview-shapes-1` | shape.ellipse shape.circle shape.line shape.polygon shape.star shape.roundedRect shape.sector | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 2 | `preview-shapes-2` | shape.ring shape.regularPolygon shape.grid shape.arrow shape.dimension | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 3 | `preview-paths-1` | path.polyline path.rect path.arc path.quadratic path.cubic path.spline path.svg path.move | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 4 | `preview-sources-1` | text text.size io.scene | G D | yes | text and imported-scene ink boxes are guesses; text pages via readScene (14a-e, A). B `99`/`b3` only touch that path: not a prerequisite |
| 5 | `preview-path-edit-1` | path.polyline path.close path.reverse path.simplify | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 6 | `preview-path-grow-1` | shape.line path.lineTo path.curveTo path.arcTo | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 7 | `preview-path-measure-1` | path.offset path.at path.divide | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 8 | `preview-style-1` | style.fill style.stroke style.opacity | G D | yes | invisible-by-default operators are told apart by node result only |
| 9 | `preview-paint-1` | style.fillRule gradient.linear gradient.radial | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 10 | `preview-transform-1` | xform.translate xform.rotate xform.scale | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 11 | `preview-transform-2` | xform.skew xform.mirror xform.matrix | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 12 | `preview-transform-3` | xform.fit | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 13 | `preview-array-1` | array.linear array.polar array.grid | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 14 | `preview-inspect-1` | inspect.bounds inspect.area inspect.perimeter | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 15 | `preview-inspect-2` | inspect.contains inspect.points inspect.count | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 16 | `preview-export-operators-1` | export.svg export.pdf | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 17 | `preview-two-1` | shape.circle bool.union | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 18 | `preview-two-2` | shape.circle bool.difference | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 19 | `preview-two-3` | shape.circle bool.intersection | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 20 | `preview-two-4` | shape.circle bool.xor | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 21 | `preview-two-5` | shape.circle group.merge | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 22 | `preview-two-6` | shape.circle clip.apply | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 23 | `preview-list-1` | list.pack arrange.align arrange.distribute | G D L | yes | assumes `list.pack` takes a drawing by keyboard. A drawing wired straight into a list input is refused on A (that is `b2`, stack C, not in this suite) |
| 24 | `preview-list-2` | list.pack group.layers bool.unionAll | G D L | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 25 | `preview-list-3` | list.pack bool.differenceAll bool.intersectionAll | G D L | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 26 | `preview-group-name` | list.pack group.named inspect.name | G D L | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 27 | `duplicate` | xform.translate | G D | yes | 16 + 13b, both A |
| 28 | `group` | xform.translate | G D | yes | keyboard only; A |
| 29 | `reconnect` | shape.circle xform.translate | G D | yes | disconnect + connect; the graph `reconnect` row is not exercised |
| 30 | `copy-paste` | xform.translate | G D | yes | `mod+c`/`mod+v` from 16 (A). Paste inside a cluster is B (`b7`), not journeyed |
| 31 | `large-document` | - | G D | yes | 32 widgets; 2 s step budget may be tight without stack C speed work (a timeout is not yet a product fault) |
| 32 | `export-formats` | - | G D | yes | A exports unitless sizes; `b4` (B) adds mm units, which the check does not require |
| 33 | `import-svg` | - | G D | yes | A importer (17). `b5`/`b6`/`b4` (B) change it, the filled rect does not need them |
| 34 | `import-dxf` | - | G D | yes | fixture is `LINE` + `$EXTMAX` only, so 17 (A) suffices; live code outlines at extent/500. `18-dxf-import` (B) is not needed |

## The other 2D journeys

| # | Journey (row) | Operators added | Rebuilt parts | Passes on A alone? | If it fails on A, note |
| --- | --- | --- | --- | --- | --- |
| 35 | `mount` | - | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 36 | `examples` | - | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 37 | `edit` | - | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 38 | `export` | - | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 39 | `undo-redo` | - | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 40 | `build` | rect | G D | yes | catalogue rows by key (needs 98-row-key, 08: A) |
| 41 | `generate` | - | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 42 | `gradient-page` | gradient.linear | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 43 | `gradient-cad` | gradient.linear | G D | yes | DXF loss notice en/de: A |
| 44 | `empty-export` | rect | G D | yes | A |
| 45 | `operators-path` | path.move path.lineTo path.offset xform.mirror | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 46 | `operators-star` | shape.star path.offset | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |
| 47 | `operators-pivot` | xform.rotate | G D | yes | first browser run: a failure is an A defect or a wrong journey assumption |

## Speed and what is outside this run

| Item | Needs | Reading a failure |
| --- | --- | --- |
| `🏎️speed` (sizes 6, 32, 200) | A + c0 (both live), rebuilt | A baseline, not a law. It fails only if a document cannot be built or no guest counters arrive. 200 may be refused by the authoring cap (`Expected 192 widgets`): then only that row is missing. High times are expected without stack C |
| `preview-direct-wire` (`b2`) | stack B, then C `05-list-input-rule` + `b2` | not in the suite on A; do not add it |
| DXF richness (`18`), length unit (`b4`), vector faults (`b5`), shared file transfer (`b6`), paste in clusters (`b7`) | stack B | no journey of this run asserts them; seeing them missing by hand is expected on A |
| Refresh scope, paging, path reuse, revision keeps (`c-1`…`c-6`) | stack C | slow repaint or repeated renders on A are expected |

## How to read a failure

1. `mount` fails: serving, activation or stale package problem; do not read any later row.
2. Only rows with a new operator fail with a missing catalogue row or unknown operator: draw/list descriptor is stale (step 2), not a product fault.
3. `step.missing`/`step.disagree`, or an ink-box mismatch in one row: check the assumptions in `06-notes.md` and `19-notes.md` before reporting a product fault.
4. A verify step that times out at 1.9-2 s while the value arrives later: speed, stack C territory; record it as such.
