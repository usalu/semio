# Run list for 1223e and 1223f

**Tree row reveal, ready for the framework batch (bim-perf leads; all paths in the ticket folder):** order 1. `entities-split-live-1223`, `converge-1223e-0` to `-4`, `split-tests-1223-after-converge`, `room-bim-1223`; 2. `tree-reveal-framework-1223.patch` (42 files); 3. `tree-reveal-bim-1223.patch` (8 files); 4. `repo run @semio-tech/ui-contract-rs:generate`, then `repo run @semio-tech/framework-rs:generate`. Notes: `tree-reveal-rebase-1223.md`. Do not apply patch 4 of 1223e directly to live.
**Open:** nothing compiled, tested or generated; the fem-2d, forms and layout test diffs were not read; `bim-model-dispatch-context` tests at 3991 of 4000 lines, `semio-ui-retained-tree-tree` already over before these patches (own counter, confirm with the gate); tell the energy session before applying.
**After the link, before 01:00:** section 1 only, few and small outputs.

**Assigning a finding:** component = Rust and `✏️s`/`🌎️hub` from the build snapshot `~/.l/3f08/c/d86e745d9b92`; shell = `🧰️framework` TypeScript/CSS from the live tree (newer than the component, with today's shell fixes); mixture = anything crossing the two (UI frames, effects, commands, events).
**Contracts compared (snapshot vs live):** one known refusal, `revealed`/`revealedRow` on tree windows (patched into the copy's decoder; the row may then not scroll into view, so 3.4 counts only with the merge in live). Live only adds: manifest fields, `run-job` event, blob wire frames; live dropped the `CopyDocumentArchive` command. Media notes are read the same on both sides. Not proven: field-by-field equality beyond the retained UI decoder; `opens.js` (1.1) is the check.

Nothing here has run. Open only copies of folders and files, never originals or repository fixtures (blocker g1-m15-427). One browser at a time, normal speed (no `BIM_HOLD_CAMERA`, no `BIM_PACE`). A failed step is recorded and the run goes on; nothing is fixed while the browser is open except a fault that blocks every later step. Results go into `../browser-findings-1223-2.md`, pictures and logs under `../🗑️generated/acc/run-1223e`.

Shorthands, from the repository root:

```bash
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"; A="$T/browser-acceptance"; OUT="$PWD/$T/🗑️generated/acc/run-1223e"; SOCK="${TMPDIR:-/tmp}/bim-acceptance.sock"; WASM=<component.wasm from the coordinator>
```

`post <file>` below means: `{ printf 'globalThis.dir=%s; globalThis.how=%s; globalThis.where=%s;\n' "'$OUT'" "'hover'" "'plan'"; cat "$A/<file>"; } | curl -s -m 600 --unix-socket "$SOCK" --data-binary @- http://x/` (set `how` and `where` for the crash steps).

## 0. Preparation (before the clock starts)

| # | Command | Expected | Record |
| --- | --- | --- | --- |
| 0.1 | `sh "$A/planb-1223e.sh" "$WASM"` | copy `~/.frz/planb-1223e`, component transpiled, shard worker refreshed; prints `PLANB_SRC=` | wasm sha256, any anchor failure |
| 0.2 | `python3 -I "$T/guest-recovery-1223/inject-trap.py" "$HOME/.frz/planb-1223e/src"` | patched shard workers listed | - |
| 0.3 | `repo capacity run --memory=1024 -- repo tools exec --light --cwd="$HOME/.frz/planb-1223e/src" bun -- "$PWD/$T/planb/serve.mjs" "$HOME/.frz/planb-1223e/src" 6320 development` (background) | `[planb] listening` | start time; a boot error means: fall back to `PLANB_SRC=$HOME/.frz/planb/src` and say so |
| 0.4 | `repo tools exec --light bun -- "$A/session.ts" "$SOCK" "$OUT" http://127.0.0.1:6320 en` (background) | `ready` | - |

## 1. First 30 minutes, most important first

| # | Question | Command | Expected | Record |
| --- | --- | --- | --- | --- |
| 1.1 | Opens, draws, lives | `post opens.js` | 4 windows, 1 wall, 0 page errors, no panic line | counts, lines, picture |
| 1.2 | Crashes 25 and 30 gone | `post drawing-race.js`, 5 times | `walls 10 alive` and `wheel while typing 30 alive` every time | every fate line |
| 1.3 | 3D of the examples (26) | `post three-d.js` | both buildings visible in 3D, no `Credits` / reconcile line | seconds, two pictures |
| 1.4 | Family House opening | stop 0.4; server 6323 with `production` as in 0.3; `repo tools exec --light bun -- "$A/targets.ts" --url http://127.0.0.1:6323 --component 1223e --only open --repeats 10 --out "$OUT/targets-open.json"` | usable under 3 s, complete under 10 s | median and quartiles, load |
| 1.5 | Tool key, edit | same server, `--only tool,wall,material --out "$OUT/targets-edit.json"` | tool key under 100 ms, edit under 200 ms | median and quartiles |
| 1.6 | Crash test | back on 6320 (0.4): `post recovery-crash.js` with (`drag`,`world`), (`drag`,`plan`), (`wheel`,`plan`), (`hover`,`plan`); then `post layout-restart.js` | windows stay, walls kept, a further wall accepted, notice "restarted"; `layout kept` | one line each, pictures |

If 1.1 fails, stop and report at once; 1.2 to 1.6 need it.

## 2. All scenarios, English and German

| # | Command | Expected | Record |
| --- | --- | --- | --- |
| 2.1 | `repo tools exec --light bun -- "$T/bim-model-from-scratch.ts" --url http://127.0.0.1:6320 --out "$OUT/model-from-scratch"` | every step ok, IFC read back | failed steps with their `failures/` folder |
| 2.2 | `… "$T/bim-small-house.ts" … --out "$OUT/small-house"` | ok up to the second export; dimensions equal before and after | same |
| 2.3 | `… "$T/bim-documents.ts" … --out "$OUT/documents"` | new, rename, save, list, reload keep every edit; page title names the document | findings 19 to 22 |
| 2.4 | `… "$T/bim-acceptance-gaps.ts" … --out "$OUT/gaps"` (runs each check in EN and DE where scripted; 50 MB IFC with progress and cancel) | `failed=0`; `look` entries looked at | `acceptance-gaps.json` |
| 2.5 | session again with `de` as last argument of 0.4, then `post opens.js`, `post notices.js` | German words everywhere | English leftovers |

`sh "$A/run-acceptance.sh" "$WASM"` with `PLANB_SRC` set runs 1.2, 1.3, 1.6, 2.1 to 2.4 and the speed measures unattended; use it for the repeat run.

## 3. New work of 23 December

| # | Scenario | Step | In | Expected | Record |
| --- | --- | --- | --- | --- | --- |
| 3.1 | Underlays PDF, DXF, picture | `post underlays.js` | **1223e** (patch 2) | each visible in the plan, undo removes it; a sheet and its PDF show it | pictures; export notes |
| 3.2 | Edit in the first picture | `post first-picture.js` | **1223e** (opening first picture) | the wall typed before completion is there afterwards, one undo removes it | times, counts |
| 3.3 | Regions while drawing | `post regions-drawing.js` | **1223e** (regions turns) | no long task over 200 ms, every wall kept | long tasks |
| 3.4 | Door picked: its wall row opens in the outliner | gaps check `picked-item-shown` | **1223e** (tree window revealed) | ok | - |
| 3.5 | Notices at the top | `post notices.js` | shell (live copy) | below the navigation bar, over no command button, stays under the pointer | top, bottom |
| 3.6 | Option+letter on the Mac | `post option-keys.js` | shell (live copy); the new keys Alt+X, W, Y, D need **1223f** | each bound Alt+letter answers | letters without answer against the BIM manifest |
| 3.7 | A stopped gesture is one undo | `post history-limit.js` | **1223f** (`history-id-guard`; `bim-1223e` has no `history.gesture-stopped`) | notice, one undo takes the kept part back | - |
| 3.8 | 3D view: edges, glass, section fills, shadows, quality, ambient occlusion, merged chunks, frame rate | `visual-3d-steps.md` | shell; see-through glass and sun need **1223f** | as listed there | frame rates house and office, pictures light and dark |
| 3.9 | Accessibility, keyboard cursor | `a11y-steps.md` | shell; the cursor in plan, section, sheet needs **1223f** | as listed there | - |
| 3.10 | Sizes and themes | `post reference-house.js`, `post sizes.js` (light and dark, 1280, 2560, tablet, phone) | both | nothing off screen or cut off | pictures, list of controls |
| 3.11 | A failed or cancelled later read-back never overwrites the archive (g1-m15-427) | `post load-failed-folder.js` (test copy data folder only); cancel variant by hand: make the file a large valid archive, press Cancel on the load band, edit, wait, close, compare bytes | **fails on today's shell**; passes with `load-failed-no-overwrite-1223` (into live after the link) | bytes unchanged, folder detached, a lasting notice | hashes before and after, notice text |

## 4. For 1223f

| # | Scenario | Step | Expected | Record |
| --- | --- | --- | --- | --- |
| 4.1 | The same house as metre, millimetre and foot file | after 2.2: `repo tools exec --light python3 -- -I "$A/units-ifc.py" "$OUT/small-house/Small-House.ifc" "$OUT/ifc"` then `post ifc-variants.js` | same counts, wall lengths 8 and 6 m in all three | counts, lengths from Properties |
| 4.2 | Site at 2,600,000 / 1,200,000 | same step, `far-site` | opens, a notice states the offset, plan and 3D sharp, rooms and areas as at the origin | pictures, areas |
| 4.3 | Document close to the history limit | `post history-limit.js` | warning from 75 %, refusal before the limit with "Save Copy Without History", reload opens | rounds, texts |

Not proven by reading before the run: the id `importUnderlay` is from `bim-1223e`; `duplicateSelection`, `openWith` and the underlay check of `underlays.js` are guesses from the gap scripts and may need the right id at first run; `convert_file_length_units` must exist in the installed IfcOpenShell.
