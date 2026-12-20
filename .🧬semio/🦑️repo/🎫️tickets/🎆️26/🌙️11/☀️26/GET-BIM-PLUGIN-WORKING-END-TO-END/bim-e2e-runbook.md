# BIM End-to-End Runbook (Playground on 6302)

`T` below means this ticket folder. Paths are relative to the workspace root.

## Before the acceptance run
- Pass the origin reported by the playground launch to `--url`. This runbook uses `http://127.0.0.1:6302`. The runner accepts an origin with path `/` and no query or hash.
- There is no Playwright. The browser driver is `T/bim-browser-smoke.ts`, which uses the repo-managed Chromium. Run it via `repo tools exec bun --`.
- Confirm that the server renders and passes the current publication checks before running the acceptance runner. Earlier runs are recorded in `bim-progress-0035.md`.

## 1. Serve
- Start a retained build of the current source with `SEMIO_LANGUAGE=en repo dev playground bim react prototype --source-cut` and record its full source digest, held source root and run ID. Capture the launcher’s complete stdout and stderr under `T/🗑️generated` when diagnosing a failure. A terminal display can truncate the diagnostic header. For an ordinary launch, use `T/serve-bim-playground.sh`.
- `curl http://127.0.0.1:6302/` must return 200.
- The receipt at `/🔌️plugin-modules/🏬️bim/🧾️receipt.json` (URL-encoded path) must be JSON with `wasmSha256`.

## 2. URLs
| Surface | URL |
|---|---|
| House Editor | `/?example=house` |
| House Viewer | `/?example=house&role=viewer` |
| Office Editor | `/?example=office` |
| Office Viewer | `/?example=office&role=viewer` |
| Demo | `/?example=demo` |

Expected counts are in `T/bim-browser-expectations.json`:

| Key | Download | Walls | Slabs | Floors |
|---|---|---|---|---|
| house | `Family-House.ifc` | 30 | 15 | 4 |
| office | `Office-Building.ifc` | 60 | 8 | 4 |
| demoEdited | `Demo-Audit-42.ifc` | 4 | 0 | 0 |

## 3. Selectors
- **Editor:** `button[data-app-id="s.bim.model@1/*#editor"][data-role="editor"][aria-pressed="true"]`
- **Viewer:** `button[data-app-id="s.bim.model@1/*#viewer"][data-role="viewer"][aria-pressed="true"]`
- **3D canvas:** the element whose `data-ui-node-key` ends with `world3d/world` and contains a `canvas`.
- **Schedule:** `[data-surface-id="window:bim-edit-schedule"]`
- **Name input:** `input[data-ui-node-key="bim-properties.name.input"]`. If it is hidden, open Inspection, then Properties.
- **Export:**
  - Unfold with `#framework.window.bimEditWorld.measures.unfold`, then open the "Export" button.
  - Checkboxes: "IFC4 (STEP)", "glTF binary (3D)", "gbXML (energy analysis)", "SVG sheet (views)".
- **BCF:** the "Issues" tab. The locator is in `T/bim-browser-smoke.ts`, around lines 466–478.
- **PDF:** the command row `[id^="command."][id$=".exportSheets"]` in `#command.category.transfer`. If that category is hidden, open `#framework.category.command` first.
- **Demo archive:** downloads as `*.semio-archive`. Re-import succeeds when `[data-notice-code="shell.documentTransfer.imported"]` appears.

## 4. Acceptance runner
```sh
repo tools exec --light bun -- 'T/bim-acceptance-runner.mjs' --url http://127.0.0.1:6302 \
  --source-root '<pinned source capture>' --provenance '<cargo-unit-provenance-release.json of this run>' \
  --component-sha256 '<served wasmSha256>' --source '<relative changed input>' --ifc-reader installed \
  --source-cut '<full source digest>' --publication source-cut --formats all
```
- For a retained launch, obtain the matching provenance path and component digest from `repo tools exec --light bun -- 'T/bim-successor-publication.mjs' <run-id> <source-digest> <source-root> 6302`. For an ordinary launch, omit `--source-cut` and `--publication` and use that launch's provenance.
- Scenarios are `house-viewer`, `house`, `office`, and `demo-edited`. Without `--scenario`, all of them run.
- Formats:
  - `--formats world` adds GLB, gbXML and SVG.
  - `--formats all` also adds BCF and PDF.
  - `--house-isolated all` runs the House formats in fresh browsers. It cannot be combined with `--formats`.
- When both House IFC and BCF succeed, the runner uses IfcOpenShell and BCF viewpoint XML to verify that each selection and isolate reference appears exactly once in the IFC file.
- `--keep-going` continues after a failed scenario.
- Before the scenarios, the runner checks:
  - the provenance and the component digest;
  - the served receipt against `--component-sha256`;
  - the served manifest against `.cache/b/p/m/browser/prototype/modules/🏬️bim/🔣️.json`;
  - `verify-bim-publication.ts`, before and after the run.
- Each scenario runs inside `capacity run --memory=3072` (2048 for demo-edited).
- Evidence goes to `T/🗑️generated/acceptance-<ts>-<rand>/`, with the receipt, manifest, logs and downloads. On failure it also writes `failures.json`.

## 5. Oracles
| Export | Command (`repo tools exec --light …`) | Checks |
|---|---|---|
| IFC | `uv run --offline --no-project --python 3.12 --with ifcopenshell==0.8.4.post1 python T/bim-ifc-oracle.py <ifc> <house\|office\|demoEdited>`, or with `--ifc-reader installed` | IFC4 schema, counts |
| glTF | `bun -- T/bim-world-format-oracle.ts <glb>` | glTF measurement |
| gbXML + SVG | `python -- T/bim-world-format-oracle.py <gbxml> <svg>` | gbXML XSD 7.03, SVG measurement |
| BCF | `python -- T/bim-house-single-format-oracle.py bcf <bcfzip>` | contains "Check the headroom above the main stair" |
| PDF | `python -- T/bim-house-single-format-oracle.py pdf <pdf>` | exactly 3 pages |

The installed oracle environments are under `.cache/b/d/m/python/environments/workspace-*/lib/python3.14/site-packages` and contain ifcopenshell 0.8.4.post1, lxml, pypdf and shapely. They are Python 3.14, while the uv path uses 3.12.

## 6. Known gaps
- The Demo archive export needs a short writable data root, for example `🗑️generated/a`.
- The publication, provenance and digest inputs must all come from the same successful run.
