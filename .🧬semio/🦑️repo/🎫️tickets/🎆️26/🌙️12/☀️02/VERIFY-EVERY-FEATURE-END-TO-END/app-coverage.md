# App and Plugin Coverage Inventory

## Scope and evidence

Read-only source inventory on 2026-12-02. This is a map of existing evidence, not proof that every feature works end to end. No test was run as part of this inventory.

The S plugin tree `✏️s/🔌️plugins` contains 35 named product families plus a tests directory: writer, mathematical, wfc, procedural, flow, GIS, VCS, animate, shooting, demonstrator, sequence, FEM, BIM, architect, process, lowpoly, reasoning, forms, layout, CAD, norm, playbook, imperative, remodel, energy, trinity, DAG, draw, raster, stdio, note, puzzle, block, space and sourcing.

Cross-plugin tests are collected in `✏️s/🧪️tests/🏘️plugin-composition`: examples include procedural renderer boot, GIS mounted probe and shell history route, drawing canvas/SVG agreement, puzzle session factory, and stdio shipped fleet. The shipped-fleet test checks Binary, TXT and GeoJSON source SQLite round trips and independent Bun SQLite integrity; its name does not establish full shipped UI coverage.

OS tests under `🧰️framework/🛍️products/💻️os/🧪️tests` include visible surfaces, plugin graph and routers, document catch-up, concurrent writes and wire bridges. `🪟️visible-surfaces/🟦️.ts` uses Ajv and fixtures to verify the browser actor's announced surface contract; it does not operate a rendered browser UI. OS MCP has `🔨️modules/🌉️mcp/🧪️tests/🔄️end-to-end/🟦️.ts`. These checks support individual contracts but do not by themselves establish complete user workflows across all 35 families.

## Extension inference trace

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️extension/🛬️lifted/🏃️runtime/🦀️.rs:352` defines an empty list placeholder, and line 358 defines an inference placeholder that always faults. A scoped search of the OS plugin tree found no call sites for either placeholder. Therefore its presence alone is not evidence that current user inference is broken.

A newer inference path exists: `🔌️plugin/⚛️reactor/💼️jobs/💡️infer/🦀️.rs:251` invokes `inference_gateway::wire_artifact_infer`; `🔌️plugin/💡️inference/🚪️gateway/🦀️.rs:299` steps the gateway under the extension inference context. `🔌️plugin/🧩️extension/🚪️retirement/🦀️.rs:136` also has a named public inference transport backed by the gateway. Their existence does not prove a real extension service is discoverable and invoked from a shipped host. Trace host-to-service wiring and run a real extension inference fixture before classifying the placeholder as a feature defect.

## Verification priorities and other leads

Highest-value next check: exercise an actual shipped S plugin through its canonical browser host, including opening a document, changing it, persisting and reloading it; correlate plugin manifests and visible commands with the existing composition tests. The open ticket `Verify S Browser Host Runtime` already targets this surface. Record each pass, failure and unverified family in the parent coverage ledger. Static surface contracts and owner-level round trips should not be counted as end-to-end UI passes.

Other explicit unfinished paths merit separate caller and feature-scope checks: OS run `--watch` warns it is not implemented (`🔨️modules/🏃️run/🏗️bootstrap/🦀️.rs:210`); default plugin app methods reject segmented download and original media import (`🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:615,651`); store draft pruning returns a validation failure (`🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🚦️cursor-admission-dispatch-and-apply-batch/🦀️.rs:330`). Defaults may be overridden, so these are leads rather than confirmed shipped failures.

`repo show projects --lang=en` was blocked waiting for the native fixed-image lease held by `tools setup all`; this inventory used repository search/CLI and read-only filesystem inspection instead. `repo ticket list` identified open repository-wide and S browser-host verification tickets.
