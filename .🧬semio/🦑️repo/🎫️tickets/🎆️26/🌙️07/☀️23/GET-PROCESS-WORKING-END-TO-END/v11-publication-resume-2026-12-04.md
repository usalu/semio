# V11 publication resume (2026-12-04)

Candidate `full-d1204-wasi-viewer-v11`, held source `process-acceptance-full-d1204-wasi-viewer-v11` (snapshot dir intact, holder pid 24576 dead, manifest sealed). No rebuild.

## Publication (done, no rebuild)
- `resume-v11-publication.sh` published all five components through `repo capacity run`, activated, verified identities. `full-d1204-wasi-viewer-v11.status` = `published status=0`; the five `*-identity.value` files match the dependency-proof artifact hashes (process `f26166aa...`, robotic `eb63eaf3...`, wood `d87f15ec...`... see files).
- Activation: "Process activation verified". The published wasm sha256 values equal the dependency-proof artifact sha256 values.

## Gate driver
`resume-v11-browser-gates.sh` (new): rewrites the source-consumer contract to fresh controller tags (`*-v11r`), runs `run-grouped-browser-acceptance.sh`, then cold laws, mounted Viewer and Chromium controllers. Required exports that the original dispatcher supplied externally: `PROCESS_ACCEPTANCE_ISOLATED_TARGET=1`, `PROCESS_ACCEPTANCE_ALL_COMPONENTS=1`.

## Findings and fixes
1. Firefox auto-updated in place at 22:09 (160 -> 161.0.1). First launches exited code 0 (updater hand-off) and left a ppid-1 headless Firefox on BiDi port 9533 (killed). Not a code defect.
2. Firefox 161 headless opens `about:home` (privileged) as first context; `browsingContext.setViewport` then fails ("System access is required" / "privileged scope"). Fix in `verify-process-firefox-bidi.ts`: every profile gets `browser.startup.page=0`, `browser.startup.homepage=about:blank`, `browser.newtabpage.enabled=false` before `FF_PREFS`. Verified: first context is `about:blank`, scenarios run end to end.
3. Transfer step X18 asserted a scene instance labelled `Imported GLB`, but the world scene labels the stock instance `Stock` (the import label is the document row). The scenario had never executed in a browser (noted as pending in earlier reports). Fixed in `gen-actions-transfer.py` (regenerated `process-actions-transfer.json`): requires exactly one instance with mesh `processed` and a document row `Imported GLB`.
