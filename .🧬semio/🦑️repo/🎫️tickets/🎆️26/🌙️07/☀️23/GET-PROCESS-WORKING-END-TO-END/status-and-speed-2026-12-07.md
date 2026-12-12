# Status and Development Speed — 2026-12-07 14:18

## Progress

| Area | State |
|---|---|
| Extension mechanism (schema) | Done. `CatalogText {en,de}`, parameters with unit/min/max/step, error/warning rules over stock/parameter/placement/constant operands, durations, 3 new recipes (slot cut, sphere cut, sphere attach). The duplicated domain catalogs were removed from the core, and `MachineCatalogs` is now `Generic \| Contributed`. All facets are updated (TS, JSON, proto, graphql, sqlite, binary, text). |
| Inference API | Done. `evaluate_capability`, `parameter_range_outcomes`, `blocks`, `outcome_reason`, `edge_distance`, `tool_volume`, `estimate_duration_seconds`. The rule-case table is checked by Rust and a `serde_json` oracle. |
| Extensions | Done. Metal: 14 machines, 22 capabilities, 103 rules. Wood: 13, 19, 91. Concrete: 12, 15, 66. Robotic: 10, 22, 145. All texts are en+de. Each extension passes 10 of 10 tests. |
| Editor preview | Done. Catalogue rows show description, tool, duration and the rule checklist. The placement ghost shows ok, warning or blocked. Workshop parameters clamp and snap to their range and step. Inspection shows rule outcomes and duration. |
| Two-human | Done at store level: 4 Rust and 4 TS tests pass. The browser journey through the Hub is still open. |
| Native tests | Green except two items (see below). Editor 200, panels 12, modes 4, wasm 14, mutations 186, model 33, inferences 31, viewer 22, and the rest. TS/bun passes 16 of 16 files. |
| Browser scenarios | 36 scenario files (2175 steps) are updated and validated, and 3 new scenarios are registered: constraints, remove-workshop-machine, drop-step. They are now running in Chrome, together with the rebuild. |
| Open items | 1. The four extension descriptors are stale: the `describe` target exceeds the project budget (1573 > 1000). 2. The catalog-json oracle can't start because of a repo-tooling internal error. 3. The cad plugin's tests need a re-run after the contribution wire limit change. All three are being fixed by the tooling agent. |

## Expected finish

- Browser phase: rebuild and republish (about 70 min cold or 6 min incremental), then 36 scenarios plus fix-and-rebuild loops. Estimate: 4–8 h, depending on how many product failures show up.
- Descriptor and oracle tooling: 2–4 h. Its builds wait behind the browser build in the capacity queue.
- After that: close the ticket and delete the generated output.

## Problems faced and fixed

- **Repo MCP down:** the ticket was reopened and is kept by hand in `🎫️ticket.json`.
- **Script runner:** `repo ./📜️script.ts test` fails outside `repo run` (`SEMIO_SCRIPT_PROVIDERS` unset). Agents call `repo cargo` directly.
- **`-p` flags:** one `cargo test` with several `-p` flags tested only the first package. The sweep now runs one package per call.
- **Memory requests:** a 7000 MB capacity request was never admitted, so 5500 is the working size.
- **Disk full:** the Rust build image is 40 GiB. A single editor test lane uses up to 32 GiB, so concurrent lanes ran out of space (mutations, harness and metal had to be re-run). This was handled with re-runs and cleaning stale `.relayout-*` folders and incremental caches.
- **Wire limit:** the bilingual catalogs (about 270 KB) exceeded the 48 KiB contribution wire limit. The framework and kit limits were raised to 512 KiB.
- **Hung swap test:** `production_maintenance_swap_publishes_the_deep_document` hung because of the decode turn budget, not permissions. The budget was scaled.
- **DSL constraint:** a record can have only one Statements field, so `CapabilityRule.left/right` became `#[dsl(block)]`, and the binary decoder now wraps block fields.
- **Sqlite sizes:** the sqlite cell counter used wrong enum names and operand row sizes. Both are fixed.
- **Host label:** the host contribution projection required a string label, but labels are now `{en,de}`. Fixed.
- **Missing labels:** en and de input-label glossary entries were missing (history-edit `LabelMissing`). Added.
- **Stale test data:** preview, workshop, workpiece window, inspection and pane-smoke tests were updated to the new catalogs.

## Anticipated

- **Browser selectors:** Inspection aria-labels with millimetre display, z position for clicks, and drop-above semantics are not grounded in code yet (listed in `scenario-update-2026-12-06.md`). Expect a few fix loops.
- **Large payloads:** wasm-guest and retained-store behaviour with 270 KB catalog payloads is not verified yet. The browser run will show it.
- **Two-human browser journey:** it needs the Hub and two Chrome contexts. Timing flakiness is likely.
- **Disk pressure:** the Rust image will fill up again during the browser build if another lane runs at the same time.

## Resource use

The machine has 10 cores and 16 GB of RAM. At 14:18 the load average was 4.4, free pages were close to zero, about 2 GB was compressed, and other apps held about 8 GB.

- **Memory:** this is the binding limit. Only one heavy cargo build (5.5 GB) fits at a time. A second one causes swap thrash or capacity-queue starvation, which is slower than running them in sequence.
- **Agents:** 2 Sonnet agents are running, one for browser e2e and one for tooling. Earlier phases ran 4 in parallel (schema, catalogs, editor, two-human) plus Haiku agents for audit, registration and other light work.
- **Concurrency:** more agents would only queue on the same build slot. Non-build work (scenario authoring, audits) was run in parallel whenever it was available.
- **Fleet:** the shared work fleet (50+ machines) was not used. It was under development, so native tools were the fallback, as the goal allowed.

## Long-term speed improvements

1. **Build-farm offload:** this is the biggest lever. Cargo builds should run on fleet machines with a shared remote cache (sccache-style, keyed by content hash), and the local machine should only link and run. One 16 GB machine per heavy build is the hard ceiling today.
2. **Smaller test link graphs:** a single editor test lane reaches 32 GiB and 15–30 min per run. Split `process3d` editor integration tests into fewer binaries, since each test target re-links the whole dependency tree. Make heavy facets (sqlite, binary, wasm) optional features of the test crates. Use `cargo nextest` with one archive per crate.
3. **Disk management:** the 40 GiB Rust image fails builds when lanes run at the same time. Admission should reserve disk per lane, not only memory, and old lanes should be garbage-collected by LRU before admission.
4. **Multi-package testing:** `repo cargo test` with several `-p` flags should test every package, or reject the call. Silently testing only the first package wasted hours.
5. **Script runner outside `repo run`:** `repo ./📜️script.ts test` should work outside `repo run` by providing `SEMIO_SCRIPT_PROVIDERS` itself.
6. **Per-plugin describe and package:** these should resolve only the plugin's dependency closure (the budget is exceeded today), and freshness tests should print the exact regeneration command.
7. **Schema-first codegen for all facets:** one schema change meant hand-editing about 10 facets (TS, JSON, proto, graphql, sqlite, binary, text, mutations, clipboard, diff) plus fixtures. Generate the facets and binary codecs from the single schema, and keep only domain logic handwritten.
8. **Fixture regeneration as a first-class command:** use a `repo run <plugin>:fixtures` instead of temporary `#[ignore]` tests and ad-hoc Python scripts in tickets.
9. **Incremental dev route:** a cold build of the browser app takes about 70 min. Prebuilt wasm artifacts for unchanged crates from the fleet cache would cut the e2e feedback loop to minutes.
10. **Browser scenarios generated from the schema and terminology:** generate scenario labels and selectors from the terminology tables and the catalog JSON, so catalog changes update scenarios automatically. This was partly done in `scenario-catalog.py`.
11. **Repo MCP reliability:** the ticket MCP disconnects and agents fall back to hand-editing JSON. Supervise and auto-restart it.
12. **Agent orchestration:** expose capacity-queue state (queued jobs, ETA) to agents so they schedule non-build work instead of blocking. A fleet-wide build queue would let many agents run truly in parallel.
