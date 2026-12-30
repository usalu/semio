# Cached browser proof-of-concept inventory

Read-only inventory at 03:27 UTC on 2026-12-27; no build, copy, or runtime check performed.

The fastest supported experiment is the authored repo ./📜️script.ts site procedural trial <ticket-output-folder> [component…] route. It selects staged components, permits unstaged components, skips absent engine deliveries, writes a trial-marked manifest and reports check findings. This is a candidate, not an observed successful editor: try a narrowly scoped trial and browser mount as soon as resource admission permits. The production route requires the complete 13-component closure.

Existing shell: .cache/b/p/m/vite/prototype/0fb88d865a3a1029/out includes index.html, assets and artifact metadata. The earlier Chromium smoke displayed the editor links but received a missing manifest 404; no editor mount was established (pages-readiness.md).

Prototype component root: .cache/b/p/m/browser/prototype/modules. Subdirectories are 🌀️procedural, 🌊️flow, 🎨️flow-extension-draw, 📃️flow-extension-list, 📝️flow-extension-text, 🔤️flow-extension-primitive, 🧊️flow-extension-brep and 🧮️flow-extension-math. Each contains browser JS, component Wasm, descriptor, 🧾️receipt.json, 🧾️sources.json, 🧾️transpile.json and .semio-artifact.json. Receipts identify profile prototype and wasm32-wasip2. Text and primitive are present now; earlier missing-component observations were point-in-time. Do not infer the remaining closure or runtime compatibility from directory names.

The prior full receipt-row comparison found managed cut f58975f9e9af matches Procedural and List, while Flow, Draw, Brep and Math differ in 9, 10, 9 and 6 rows. Compatibility of Text and Primitive with that cut was not checked here. The selected-input comparison of cuts 8102e58d8c15 and 61236661e64e found 17 changed source paths across the seven examined components. These records do not establish an exact-cut coherent set or release eligibility.

Engine product roots are .cache/b/p/m/c/<full-source-digest>/browser/<profile>/flow and .../browser/<profile>/wasm-packages, with font pack at .../infinite/release/fonts. The f589 prototype root contains Flow and four wasm-package directories. The 741ac68eb5a81102b729db9a0def33106bd77c7335a1d9c63de06e2d7962d52f release root contains Flow, four wasm-package directories and fonts. Prior exact-cut verification recorded all five engines for 741ac, including Flow Wasm SHA-256 883ed42c2b8f7534b19e523dcc5bab234a74523acfb1c30febe5efcff5979822 and font pack SHA-256 05c4bbb7d07a3ee0c77274d546a3a4c5942366ccbc82eedad18b4885aa21fc5a. Artifact metadata is adjacent. This cut predates the restored Flow page-input module; no supported cross-cut re-attestation was found (engine-cross-cut-provenance-audit.md).

Evidence: repo runs 20261227T032732442Z-97298-juk7z6, 20261227T032740711Z-97731-ttnstn, 20261227T032756944Z-98555-1ake9g; prior records pages-readiness.md, production-build.md and prototype-source-cut-comparison.md.
