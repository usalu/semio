# BIM End-to-End Playground Runbook

`T` below means this ticket folder. Paths are relative to the workspace root.

## Before the acceptance run
- Pass the origin printed by the playground launch to `--url`. The launcher can allocate an agent-specific port. Use the origin with no query or hash.
- The acceptance runner drives repo-managed Chromium through `T/bim-browser-smoke.ts`. Run it via `repo tools exec bun --`.

## 1. Serve
- Start the playground with `T/serve-bim-playground.sh`, which runs `repo ./📜️script.ts dev playground bim react prototype`.
- Check that the root of the printed origin returns HTTP 200.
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
repo tools exec --light bun -- 'T/bim-acceptance-runner.mjs' --url '<printed playground origin>' \
  --source-root '<pinned source capture>' --provenance '<cargo-unit-provenance-release.json of this run>' \
  --component-sha256 '<served wasmSha256>' --source '<relative changed input>' --ifc-reader installed
```
- Scenarios: `house-viewer`, `house`, `office`, `demo-edited`. Without `--scenario`, all of them run.
- Formats:
  - `--formats world` adds GLB, gbXML and SVG.
  - `--formats all` also adds BCF and PDF.
  - `--house-isolated all` runs the House formats in fresh browsers. It cannot be combined with `--formats`.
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
- Preserve the verdict, component digest, scenario and format outcomes, and oracle results in a Markdown report at the ticket root. The generated browser evidence can be cleaned at ticket closure.
