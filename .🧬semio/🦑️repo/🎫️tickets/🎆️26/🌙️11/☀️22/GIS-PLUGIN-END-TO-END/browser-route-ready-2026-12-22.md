# 🧭️ GIS browser route readiness — 2026-12-22

Read-only exploration. No source edited, no server started, no cargo run, no git state changed.
Ticket folder paths are relative to `GIS-PLUGIN-END-TO-END/`. Repo paths are relative to `/Users/ueli/Documents/semio/`.
Status tags: **[confirmed]** = read in the file; **[inferred]** = derived, not run; **[not found]** = searched, absent.

## 1. Browser acceptance scripts (ticket folder)

### Runner and plan
- Plan: `browser-acceptance-plan.md` lines 5–6 (launchers), 11 (runner command), 13–15 (assertions). **[confirmed]**
- Runner: `browser-acceptance.mjs`. **[confirmed]**
  - Command (from repo root): `repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/browser-acceptance.mjs <stage>` (plan line 11).
  - Accepted stages (code, line 32–34): `gis2d`, `gis3d`, `gis3d-deep`, `shell`, `shell-archives`, `shell-terrain-archive`, `shell-first`, `shell-map`, `shell-index`. The plan lists only `gis2d|gis3d|shell`; the code is the superset.
  - Env read by the runner:
    - `SEMIO_GIS_ACCEPTANCE_BASE_URL` — required (line 11). Must be `http://127.0.0.1:<port>/` with no path, query or credentials (line 12). Missing it throws.
    - `GIS_CHROMIUM_CHANNEL` — defaults to `chrome` (line 10).
    - `SEMIO_GIS_TERRAIN_ARCHIVE=1` — adds `--terrain-archive` to the `shell` stage (line 23).
    - `SEMIO_GIS_FIRST_OPEN_TIMEOUT_MS` — defaults to 7200000 for `shell-first`/`shell-map` (line 35).
    - `SEMIO_GIS_ACCEPTANCE_OUTPUT_DIR` — set by the runner itself to `🗑️generated` (line 9).
  - Health check: fetches the base URL and fails on non-OK HTTP (lines 36–38).
  - On failure, `holdFailedTerrainStage` (from `terrain-failure-hold.mjs`) may keep the process alive for up to 10 min when a marker file exists for a `gis3d`/`gis3d-deep` failure (`terrain-failure-hold.mjs`, whole file). **[confirmed]**

### gis2d
- Runner case (`browser-acceptance.mjs` line 14): `map/📜️devices.mjs <url> --browser=chromium --device=Desktop Chrome --edit --modes`, where `map` = `../../../🌙️08/☀️29/GIS-MAP-END-TO-END` (resolves to `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️29/GIS-MAP-END-TO-END/📜️devices.mjs`). **[confirmed]**
- Standalone capture: `capture-gis2d-standalone.mjs` (the only browser-driving capture script in the folder). **[confirmed]**
  - Command: `repo tools exec node -- .../GIS-PLUGIN-END-TO-END/capture-gis2d-standalone.mjs` (optionally `--preflight`, line 51).
  - Env:
    - `SEMIO_GIS_CAPTURE_BASE_URL` — optional, defaults to `http://127.0.0.1:6040/` (line 12).
    - `SEMIO_GIS_CAPTURE_MODE=retained` — writes `🗑️generated/gis2d-retained-painted.png` and role `retained-gis2d-map`; otherwise `gis2d-standalone-painted.png` (lines 10–11, 58).
    - `GIS_CHROMIUM_CHANNEL` — defaults to `chrome` (line 145).
  - Both env vars are set by `supervisor.mjs` line 90, which is the only place that sets `SEMIO_GIS_CAPTURE_*`. **[confirmed]**
  - Assertions and actions, in order (lines 40–61):
    1. Page HTTP response OK (line 41).
    2. A `[data-shell-ready]`, `[data-shell-error]` or `[data-shell-not-found]` element attaches (lines 42–43).
    3. That element's `data-shell-ready` equals `gis2d` (line 44, from `devices.json`). **See section 4: no non-test source sets it.**
    4. Active map canvas visible; if a `.semio-tiled-map-host [role=alert]` appears, click the `Retry` button once and wait (lines 24–37).
    5. Canvas bounding box at least 120×120 CSS px (line 47).
    6. Loop: screenshot canvas until it has more than 2 distinct quantized colors, at least one tile delivered (`/osm/…png` or `/vt/…pbf` with matching media type), no pending tile requests, 200 ms since last tile completion, and the frame is stable (lines 48–60).
    7. No page errors before capture (line 56). Output is written with `flag: "wx"`.
  - Retained-mode `Retry` and alert selectors: `TiledMapHost/🟦️.tsx` lines 36–39 render `<p role="alert" data-map-renderer-failure>` and a `Button` with `retryLabel` **[confirmed]**.
- Devices/map flow actions (`map/📜️devices.mjs`, read via grep): open Inspection tab, click engagement toggle, `action.addFeature` execute, `Measures` unfold, `Render Mode` and `Vector Style` comboboxes, select `Land` layer, read `data-gis-probe-touch` / `data-gis-probe-key` on the canvas (lines 155–175, 431, 441). **[confirmed by grep; full flow not read]**

### gis3d
- Runner cases (`browser-acceptance.mjs` lines 15–19 and 20–22). Terrain folder: `../../☀️20/GIS-TERRAIN-AND-OVERLAYS-END-TO-END/`. **[confirmed]**
  - `gis3d`, sequentially:
    - `verify-terrain-browser.mjs <url>`
    - `verify-terrain-exchange-browser.mjs <url>`
    - `verify-terrain-maximum-grid-browser.mjs <url>`, then with `--nodata`, then with `--repair-nodata`
  - `gis3d-deep`:
    - `verify-terrain-exchange-browser.mjs <url> --strokes`
    - `verify-terrain-exchange-browser.mjs <url> --contours --exchange-only`
    - `verify-terrain-exchange-browser.mjs <url> --archive --long-archive --exchange-only`
- Command: `repo tools exec node -- .../GIS-PLUGIN-END-TO-END/browser-acceptance.mjs gis3d` with `SEMIO_GIS_ACCEPTANCE_BASE_URL=http://127.0.0.1:<6083 or ephemeral port>/`.
- Assertions and actions found by grep (scripts not read end to end): **[confirmed by grep]**
  - Reads `data-history-json`, `data-interaction-json`, `data-camera-json` from the 3D host.
  - Terrain tree rows and `Raise Terrain` (pressed state), `Terrain Data`, `Execute`, `Grid size`, `Region ID`, `Contour Interval (m)`, `Elevation Step (m)`, `Move Position`, `Column from West`.
  - Uploads generated fixtures: `grading-lot.geojson` (exchange, line 306), `missing-samples.asc`, `repair-samples.asc` (maximum-grid, lines 21, 26). These are created in the test, not required on disk.
  - Role chips `[data-slot="surface-role-chip"][data-role=viewer|editor]`.

### shell (signed path not required for this)
- Runner case (line 23): `verify-s-shell-terrain.mjs <base> --exchange --strokes --capture-map-viewer`, plus `--terrain-archive` if `SEMIO_GIS_TERRAIN_ARCHIVE=1`. **[confirmed]**
- Other stages: `shell-archives`, `shell-terrain-archive`, `shell-first` (map-only then full), `shell-map`, `shell-index` (lines 24–31).
- `verify-s-shell-terrain.mjs` actions, from grep: Home `s-home-create-space` → `Create Space` dialog (`Name` textbox, `Create`), Studio `Catalogue` tab, drag `2D Map` option, `Create Artifact` dialog with `Kind` combobox, `Editor`/`Viewer` text, `Open`/`Delete` buttons, `Delete Space?` dialog, `Raise Terrain`, `Execute`. Waits for `[data-semio-os-ready][data-history-json]`.
- Signed variant: `shellAcceptanceStagesV1(retained)` returns `shell-first`, `shell-archives`, `shell-index` (`supervisor.mjs` lines 41–43). **[confirmed]**

### Other capture scripts (not browser)
- `capture-hub-source-cut.mjs`, `capture-gis2d-source-cut.mjs`, `hold-signed-source-cut.mjs`, `capture-membership.mjs`: source-cut and snapshot helpers. No browser. **[confirmed]**
- `verify-cold-browser-activation.mjs`: a Chrome persistent-context check of `semioReactActivateOnDemand`. Not wired into the runner. Takes one URL argument (`process.argv[2]`, must be loopback `/`). **[confirmed]**

## 2. Served origins and the ready line

### Ports
- `🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust/Cargo.toml`:
  - line 29: `variant = "gis2d"` with `ports = { react = 6040, wgpu = 6140 }`. **[confirmed]**
  - line 48: `variant = "gis3d"` with `ports = { react = 6083, wgpu = 6183 }`. **[confirmed]**
  - Also present, not asked: line 37 `verfolgen` react 6032.
- The plan (`browser-acceptance-plan.md` lines 5–6) says the same ports. **[confirmed]**
- The actual port used at runtime is ephemeral in supervisor mode. The supervisor reads the URL from the ready line; it does not assume 6040/6083. **[confirmed]**

### Ready line
- Emitter: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts` line 170:
  - `console.log(\`[dev] serving ${variant} for agent ${owner} at ${lease.origin}\`)`
  - Printed in the readiness callback, after a TCP-ready check (`awaitTcpReady`, 600 s deadline, 250 ms interval). **[confirmed]**
- Concrete line for each: `[dev] serving gis2d for agent <owner> at http://127.0.0.1:<port>` and `[dev] serving gis3d for agent <owner> at http://127.0.0.1:<port>`. The `s` shell prints `[dev] serving s for agent …`. **[inferred from the template and the regexes below]**
- The consumer is `supervisor.mjs` lines 3–9. Its regex for gis2d/gis3d is `^\[dev\] serving gis2d for agent .+ at (http:\/\/\S+)$` (and `gis3d`). It accepts only `127.0.0.1` or `0.0.0.0` with a port and path `/`, and rewrites `0.0.0.0` to `127.0.0.1`. **[confirmed]**
- Launcher command as the plan states it (root `📜️script.ts`, file present): `repo ./📜️script.ts dev playground gis2d react prototype` (plan line 5). **[confirmed as text in plan]**
  - I did not trace root `📜️script.ts` into `serve/🟦️.ts`. Whether this exact command prints the line above is **[inferred]**. The supervisor passes the same argv shape plus `standaloneCut` (`supervisor.mjs` line 88).
- Launcher registry: `🌎️hub/.../Cargo.toml` `[[package.metadata.semio.playground]]` is the declaration; the generated registry the plan mentions was not opened. **[not verified]**

## 3. Signed Hub shell acceptance

- Entry: `relaunch-signed-loop.sh` (retries up to 30 times) → `relaunch-signed-hub.sh`. **[confirmed]**
- `relaunch-signed-hub.sh`:
  1. Waits for a quiet tree (no `.rs` changes in 3 min) or the capacity grant.
  2. Captures a Hub cut: `capture-hub-source-cut.mjs` (holds 20 min, line 16), or reuses `REUSE_DIGEST` via `hold-signed-source-cut.mjs` (holds 60 min).
  3. Launches `repo capacity run --memory=${SIGNED_MEMORY:-6144} --jobs=${SIGNED_JOBS:-2} -- repo tools exec --light bun -- supervisor.mjs --retained-hub=<digest>`.
  - Needs `~/.local/bin` on PATH (line 6). **[confirmed]**
- `supervisor.mjs`, what it needs:
  - A live `repo capacity` reservation with 1–4 jobs and at least 1024 MiB (`assertSupervisorGrantV1`, line 61–62). **[confirmed]**
  - `S_HUB_URL` unset and `S_LOCAL_ONLY` not `1`/`true` (line 63). **[confirmed]**
  - A free loopback port for the private Hub (line 65).
  - The Hub, then the `s` playground (`dev playground s react prototype`), then `/_semio/dev/local-session` must answer (line 98), then `shell-first`, `shell-archives`, `shell-index` (lines 99–100).
- **Keys, certificates, accounts, signing**: none found in `supervisor.mjs`, `relaunch-signed-hub.sh`, `relaunch-signed-loop.sh`, `signed-retry-lib.sh`, `hold-signed-source-cut.mjs`, `capture-hub-source-cut.mjs`. **[confirmed by reading]**
  - "Signed" here means a checkout-snapshot digest (`/^[a-f0-9]{64}$/`, `signed-retry-lib.sh` line 2–5), not a key-based signature in these files.
  - I did not read the Rust/TS behind `repo capacity` or the Hub's cut verification, so whether a trusted machine key or signed archive is needed there is **[unverified]**.
- **User input**: no prompts, readline, stdin or password reads in these files. **[confirmed by grep]**
  - The waits are timers (capture 20 min, source hold 60 min, failure hold 10 min), not input.
  - Failure retry sleeps 60 s between attempts (`relaunch-signed-loop.sh`).
- Documented caveat: `signed-shell-map-acceptance.md` says signed end-to-end behavior "remains to be verified on the trusted running release" (**[confirmed text]**).

## 4. Selectors and UI strings: not found in current source

Search roots: `✏️s/🔌️plugins/🌍️gis` and `🧰️framework`, excluding `node_modules`, `target`, `.🧬semio`, and test folders (`/tests/`, `/🧪️tests/`, `.test.`) unless noted. Strings were matched case-insensitively. Attribute names were matched on the bare name. Only these failed:

| # | Selector or string | Used in | Grep used | Result |
|---|---|---|---|---|
| 1 | `data-shell-ready`, `data-shell-error`, `data-shell-not-found` (shell-state gate; expected value `gis2d`) | `capture-gis2d-standalone.mjs:42–44` | `grep -rnF -e "shell-ready" -e "shell-error" -e "shell-not-found" 🧰️framework ✏️s/🔌️plugins/🌍️gis` | Only hits are a doc comment in `ShellHost/🖼️canvas-footer/🟦️.tsx:15–16` that describes a mirror onto `[data-shell-id]`, plus tests. No non-test code writes the attribute. **Likely failure at capture line 44** unless it is built dynamically (not seen). |
| 2 | `data-gis-probe-touch`, `data-gis-probe-key` (canvas attributes) | `map/📜️devices.mjs:431, 441` | `grep -rlF "gis-probe" .` (repo-wide, excluding `.🧬semio`, `node_modules`, `target`) | 0 files. Nothing in the repo sets them. |
| 3 | Dialog name `Delete Space?` (exact) | `verify-s-shell-terrain.mjs` | `grep -rliF "Delete Space?"` over both roots (non-test) | 0 files. Closest: `Delete space` / `Delete space permanently` in `🛂️SpaceAdministration/🟦️.tsx` lines 67, 69 (lowercase `s`). The shell test expects the exact title with `?`. |
| 4 | `framework.window.gis2dMain.*` element aliases | `map/📜️devices.mjs:155–175` | `grep -rnF "gis2dMain"` | Literal absent. Window kind `gis2d-main` exists as `GIS2D_PLAY_WINDOW_MAIN = "gis2d-main"` in `✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🟦️.ts`. Whether the `framework.window.<id>` alias is composed from it was not verified. **Not a confirmed failure.** |
| 5 | DOM IDs `action.addFeature`, `action.clearOverlays` | `map/📜️devices.mjs`, `verify-s-shell-terrain.mjs`, `verify-terrain-*.mjs` | `grep -rnF "action.addFeature"`, `grep -rnF "action.clearOverlays"` | Literal absent. The underlying tool names exist in Rust (`✏️editor/🦀️.rs:171` `"clearOverlays" as "clear-overlays"`; `🕹️commands-and-retained-jobs/🦀️.rs:25` `"addFeature"`). The `action.<id>` form is probably composed at runtime. **Not confirmed.** |
| 6 | `data-history-json` attribute on the shell and 3D hosts | `verify-s-shell-terrain.mjs`, `verify-terrain-*.mjs`, `[data-semio-os-ready][data-history-json]` wait | `grep -rnF "data-history-json"` (non-test) | Only prose/comment hits in the lines I checked; no producer confirmed. **Unverified**, not confirmed missing. |

Confirmed present (non-test source):
- `semio-tiled-map-host` — `TiledMapHost/🟦️.tsx:33`.
- `data-map-renderer`, `data-map-renderer-failure` — `TiledMapHost/🟦️.tsx:37`.
- `role="alert"` with `Retry` button — `TiledMapHost/🟦️.tsx:37–38`; `Retry` = `ui.common.retry` → `"Retry"` in `🌐️i18n/⚙️configuration/🟦️.ts:543`.
- `data-semio-os-ready` — `ShellHost/🟦️.tsx:216`.
- `data-camera-json`, `data-interaction-json` — `World3dHost/🟦️.tsx:152, 157`.
- `Create Space` (7 files), `Create Artifact` (6), `Vector Style` (11), `Render Mode` (14), `Raise Terrain` (2), `Terrain Data` (1), `Fill Missing Samples` (1), `Contour Interval` (1), `Column from West` (1), `Region ID` (3), `Elevation Step` (5), `Move Position` (4), `2D Map` (2), `Execute` (717, generic).
- Not missing: `grading-lot.geojson`, `grading-lot`, `repair-samples.asc`, `missing-samples.asc` are generated by the test scripts themselves (`verify-terrain-exchange-browser.mjs:303–306`; `verify-terrain-maximum-grid-browser.mjs:21, 26`).

Limits: a selector built from a template string (for example `data-shell-${state}`) would not show up in these greps. Items 1, 2, 3 are the ones I'd check first in a live run.

## Summary of what to run

Confirmed in files, not run:
- gis2d: `SEMIO_GIS_CAPTURE_BASE_URL=<ready origin> SEMIO_GIS_CAPTURE_MODE=retained repo tools exec node -- …/capture-gis2d-standalone.mjs` (step 2 will likely fail; see table item 1). Or `SEMIO_GIS_ACCEPTANCE_BASE_URL=<origin> repo tools exec node -- …/browser-acceptance.mjs gis2d`.
- gis3d: `SEMIO_GIS_ACCEPTANCE_BASE_URL=<origin> repo tools exec node -- …/browser-acceptance.mjs gis3d`.
- shell: same runner with `shell` / `shell-first` / `shell-index`. The `Delete Space?` dialog check (item 3) is in `shell` and `shell-index`.
- Signed: `relaunch-signed-loop.sh` (needs `repo capacity`, `bun`, `~/.local/bin`, no `S_HUB_URL`).

## Correction 2026-12-22

Section 4 says nothing in production sets `data-shell-ready`. That is wrong: `ShellHost/🖼️canvas-footer/🟠️footer-items/🟦️.tsx:87` sets it through `shellRoot.dataset.shellReady`, which a literal attribute grep misses. The same may hold for the other `data-*` names listed there.

## Correction: no selector is missing
- `data-gis-probe-touch` and `data-gis-probe-key` are written by the acceptance script itself (`📜️devices.mjs:428` and `:438`), then read back. The app does not need to provide them.
- The dialog `Delete Space?` is defined in the Home editor (`✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/…/✏️editor/🦀️.rs:684`).
