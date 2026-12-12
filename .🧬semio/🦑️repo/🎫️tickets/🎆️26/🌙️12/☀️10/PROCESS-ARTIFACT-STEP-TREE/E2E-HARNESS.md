# 🧭 Running one Process browser scenario end to end

Ticket `T=.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE` (repo root `/Users/ueli/Documents/semio`).
Old harness folder `OLD=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END`.

## Files read

- `OLD/run-chrome.sh`: serial Chrome runner, one `repo capacity` grant per scenario, appends `<V>-summary.txt`. Its usage text still names `run-chrome-scenarios.sh`; the file that exists and is used is `run-chrome.sh`.
- `OLD/verify-process-chrome.ts`: Playwright driver (`channel: "chrome"`, headless, SwiftShader WebGL). Runs each scenario step and writes the report.
- `OLD/chrome-input.ts`: trusted pointer, wheel and key translation for the `input` field.
- `OLD/actions-preload.js`: defines `window.__h` (assertions, `until`, `nm`, `ptr`, `panel`, `stepsNow`, `ctxmenu`, `ready`). Loaded when `PROCESS_ACTION_PRELOAD=1`.
- `OLD/actions-lib.py`: scenario DSL (`step`, `wait`, `save`). Imported by `T/gen-actions-tree.py`.
- `OLD/gen-actions-machines.py`, `OLD/gen-actions-drop-step.py`: example generators (pointer drags, `input` gestures, Catalogue arming).
- `OLD/gen-actions-de.py`: how German variants are made from English scenarios.
- `OLD/process-e2e-result-2026-12-07.md`: the dev-server command, the per-scenario pass table and how results are reported.
- `OLD/run-forest-render.sh`: the Firefox BiDi variant. Not used here; Chrome only.
- Terminology: `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs` (`Process3dLabels`).

## 1. Capacity and disk

- The machine has 16 GB. Keep one heavy job at a time: the dev app needs 3 GB, one Chrome scenario 1.8 GB, a process3d editor cargo link about 7 GB.
- Check the disk before a run: `df -h /System/Volumes/Data`. Below about 15 GB free, run `repo cache gc` and prune cargo units older than 12 h while no cargo runs.

## 2. Start the dev app on port 6022 (detached)

```sh
cd /Users/ueli/Documents/semio
export T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE"
mkdir -p "$T/🗑️generated"
SEMIO_LANGUAGE=en SEMIO_VITE_HMR=0 S_OS_PORT=6022 nohup repo capacity run --memory=3072 -- repo ./📜️script.ts dev playground process3d react prototype > "$T/🗑️generated/dev-6022.log" 2>&1 & echo $! > "$T/🗑️generated/dev-6022.pid"; disown
```

- Record the pid (`$!`); kill only that pid later. Never `pkill -f`.
- Never wrap it in `timeout`. A first build takes about an hour (last compile unit `semio_hub_process_component`).
- Wait for readiness with the Monitor tool or by polling `curl -sf -o /dev/null http://127.0.0.1:6022/` and the log. Do not poll in a foreground loop past the 600 s tool limit.
- Before browser runs, acceptance.sh also verifies the served publication from `OLD`: `"$B" "$OLD/publish-hub.ts" process --verify --with-provenance` and `"$B" "$OLD/activate-published-process.ts" --verify`, run from `$R`. Only needed when the served bundle is stale.

## 3. Generate the scenarios

```sh
cd "$T"
python3 -I gen-actions-tree.py     # writes process-actions-tree.json (EN) and process-actions-tree-de.json (DE)
```

`SEMIO_E2E_ACTIONS_LIB` overrides the absolute path of `actions-lib.py` if it moves.

## 4. Run one scenario

The runner and the driver resolve scenario names inside their own folder (`join(import.meta.dir, scenario)`, `[a-z0-9-]+\.json` only) and write logs into `OLD/🗑️generated`. Until that is patched (see below), the generated scenario must sit in `OLD`.

```sh
cd "$OLD"
cp "$T/process-actions-tree.json" "$OLD/process-actions-tree.json"   # interim, until SCENARIO_DIR is supported
V=tree nohup ./run-chrome.sh tree > "$T/🗑️generated/tree-run.log" 2>&1 & echo $! > "$T/🗑️generated/tree-run.pid"; disown
```

German variant (the runner's `SEMIO_LANGUAGE=en` only affects the CLI; the German UI is selected by the scenario's first step, a Settings language switch copied from `process-actions-locale.json` L1):

```sh
cd "$OLD"
cp "$T/process-actions-tree-de.json" "$OLD/process-actions-tree-de.json"
V=tree-de SEMIO_LANGUAGE=de nohup ./run-chrome.sh tree-de > "$T/🗑️generated/tree-de-run.log" 2>&1 & echo $! > "$T/🗑️generated/tree-de-run.pid"; disown
```

Equivalent direct call (what the runner does per scenario):

```sh
B=$(SEMIO_LANGUAGE=en repo tools exec --light bun -- -p process.execPath)
PROCESS_ACTION_PRELOAD=1 SCENARIO=process-actions-tree.json TAG=tree \
  repo capacity run --memory=1800 --cpu=1 -- "$B" "$OLD/verify-process-chrome.ts" tree
```

Prerequisites: installed Google Chrome (`channel: "chrome"`), `playwright` resolvable from `OLD`, the dev app on `http://127.0.0.1:6022/` (`PROCESS_URL` overrides it), `BROWSER_MEMORY` overrides the 1800 MB grant.

Recommended harness patch (not applied; it is outside `T`):
- `verify-process-chrome.ts`: resolve `SCENARIO` from `process.env.SCENARIO_DIR ?? import.meta.dir`, and accept an absolute path there.
- `run-chrome.sh`: pass `SCENARIO_DIR="$T"` and write logs under `T/🗑️generated`.
- With both, the copy step disappears and no logs land in `OLD`.

## 5. Results

Per tag (`tree`, `tree-de`), in `OLD/🗑️generated` (or `T/🗑️generated` after the patch):

- `<V>-<n>-out.txt`: runner output. `<V>-summary.txt`: one line per scenario, `steps=<ran> failure=<text>`.
- `<TAG>-report.json`: `steps[]` (name, result, canvas evidence), `errors[]`, `failure`, `documentText` (first 4000 chars on failure), `diagnostics[]`, `browser`, `scenarioSha256`.
- `<TAG>-<k>.png`: screenshot for each `capture: true` step (`k` = step index). `<TAG>.png`: final canvas. `<TAG>-failure.png`: page on failure.

A scenario passes when `failure` is null and `steps.length` equals the number of steps in the file (41 EN, 42 DE). The step's own `h.ok` messages appear as `ASSERT ...` in `failure`.

## 6. Reap the browser

- The driver calls `browser.close()` in `finally`. A killed runner can leave Chrome orphaned (ppid 1).
- Find candidates: `ps -axo pid,ppid,lstart,command | grep -i "chrome" | grep -v grep` and keep rows with `ppid 1` started after your run.
- Kill only pids you recorded (`tree-run.pid`, the Chrome pids you matched by start time). Never `pkill -f`.
- Stop the dev app with the pid in `dev-6022.pid` when you are done.

## 7. Scenario file contract (what the generator emits)

- Step fields: `name`, `js` (runs first, wrapped as `(async()=>{const h=window.__h;…})()`), `pointer` (returns `[x,y]` JSON; click, `button: 2` for right-click), `input` (JSON array of pointer or wheel sources), `keys` (Playwright key names such as `Shift+F10`, `Escape`, `ArrowDown`), `until`, `settleMs`, `timeoutMs`, `capture`, `minCanvasPixels`.
- Order inside one step: `js`, `pointer`, `input`, `keys`, `until`, settle, capture. Assertions are separate steps whose `js` throws `ASSERT ...`.
- Hover uses `input` with a `pointerMove` (trusted). There is no hover-only field.

## 8. Notes and assumptions

- The default demo loads with four steps. The generator records existing rows in T0 (`window.__base`) and identifies new Cut, Drill and Attach rows by label count difference. It does not assume an empty model.
- Piece ids are not visible in the UI. Piece 1 and piece 2 mean the first and second child of the new Cut row in DOM order, which matches DESIGN.md `#0` and `#1` only if lump ordering puts the lower-x lump first.
- Disable and Delete Step labels are not in `Process3dLabels` yet. They are hard-coded with `TODO-LABEL`.

## TODO-SELECTOR and TODO-LABEL (UI still being built)

Mark is in `gen-actions-tree.py`; resolve them there and rerun the generator.

1. Tree role and attributes: `[role=treeitem]`, `aria-level`, `aria-expanded`, `aria-selected`, `[data-slot=tree-label]` child (TREE `rows`, `lvl`, `label`, `selected`).
2. Viewport highlight key in `.semio-world-3d-host[data-selection-json]` (`hover` or `hovered`); TREE `viewportHover`.
3. Disabled marking: `aria-disabled`, `data-enabled="false"`, or dimmed opacity (TREE `dim`).
4. Attach may open a component picker: `[role=option]` (T17b). Dialog or listbox selector unknown.
5. Attachment node row label (`component`, T18 only checks the count, the label is TODO-LABEL).
6. Disable menu item (`disable`, EN "Disable", DE "Deaktivieren"), Delete Step (`delete`, EN "Delete Step", DE "Schritt löschen"). Not in `Process3dLabels`.
7. German tab label of the Artifact panel (`artifact`, DE "Artefakt"; EN "Artifact" already used by drop-step).

## 6. SCENARIO_DIR patch applied (2026-12-10)

`run-chrome.sh` and `verify-process-chrome.ts` in the old ticket now read scenarios from and write results to
`SCENARIO_DIR` (default: their own folder), so no copy is needed:

```sh
cd "$OLD" && SCENARIO_DIR="$T" V=tree nohup ./run-chrome.sh tree > "$T/🗑️generated/tree-run.log" 2>&1 & disown
```
