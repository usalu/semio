# Really measured: compile steps that passed their limit

Source: the memory guard of the hub (`warden/alarms.jsonl`, 19 to 28 December), which names the unit and its limit; the largest value of each unit. Plus two lines from worker-readiness's recorder.

| MB | Unit | Target | Kind | Limit | Times | Largest seen |
|---|---|---|---|---|---|---|
| 7059 | `semio_os_mcp_plugin_runtime` | host | library | 3440 | 44 | 27 Dec 13:54 |
| 6137 | `semio_hub_note_component` | wasm32-wasip2 | final | 5290 | 2 | 21 Dec 04:33 |
| 4174 | `repo` | host | final | 4096 | 1 | 23 Dec 02:05 |
| 4037 | `semio_s_artifact_bim_model_snapshot` | wasm32-wasip2 | library | 3190 | 3 | 23 Dec 06:46 |
| 3625 | `semio_draw_member_decode` | wasm32-wasip2 | library | 1536 | 8 | 24 Dec 00:26 |
| 3022 | `semio_plugin_actor_input_decoder` | wasm32-wasip2 | library | 2508 | 61 | 26 Dec 20:20 |
| 2995 | `semio_plugin_actor_input_wire` | wasm32-wasip2 | library | 2496 | 46 | 23 Dec 11:31 |
| 2907 | `semio_s_artifact_stdio_txt_tests` | wasm32-wasip2 | library | 2900 | 1 | 23 Dec 06:40 |
| 2579 | `semio_s_artifact_stdio_semio_presentation_member` | wasm32-wasip2 | library | 2500 | 2 | 26 Dec 21:02 |
| 2363 | `semio_framework_print` | host | library | 1536 | 2 | 25 Dec 19:04 |
| 2243 | `semio_s_artifact_stdio_binary_editor` | wasm32-wasip2 | library | 1746 | 17 | 23 Dec 07:19 |
| 1910 | `semio_plugin_actor_input_decoder` | host | library | 1714 | 17 | 26 Dec 18:44 |
| 1846 | `semio_hub_bim` | wasm32-wasip2 | library | 1536 | 1 | 23 Dec 10:15 |
| 1794 | `semio_os_store_space` | host | library | 1783 | 1 | 27 Dec 09:40 |
| 1706 | `semio_s_artifact_norm_en1995_diff` | host | library | 1536 | 3 | 23 Dec 07:58 |
| 1705 | `semio_s_artifact_norm_en1998_model` | host | library | 1536 | 2 | 23 Dec 09:35 |
| 1675 | `semio_s_artifact_stdio_dwg_snapshot_objects_entities` | wasm32-wasip2 | library | 1536 | 2 | 27 Dec 17:11 |
| 1657 | `semio_hub_draw_editor_app` | wasm32-wasip2 | library | 1536 | 1 | 24 Dec 00:33 |
| 1623 | `semio_framework_artifact_flow_flow_document` | wasm32-unknown-unknown | library | 1536 | 1 | 19 Dec 12:36 |
| 1614 | `semio_s_artifact_energy_model_snapshot_state` | wasm32-wasip2 | library | 1536 | 1 | 26 Dec 10:00 |
| 1600 | `semio_hub_raster_viewer_app` | wasm32-wasip2 | library | 1536 | 1 | 23 Dec 09:45 |
| 1589 | `semio_plugin_actor_input_wire` | wasm32-unknown-unknown | library | 1536 | 1 | 19 Dec 19:22 |
| 1560 | `semio_hub_draw_viewer_app` | wasm32-wasip2 | library | 1536 | 1 | 21 Dec 02:51 |
| 1557 | `semio_s_artifact_bim_model_quantities` | wasm32-wasip2 | library | 1536 | 1 | 23 Dec 10:00 |
| 1538 | `semio_os_flow_host_core` | wasm32-unknown-unknown | library | 1536 | 1 | 19 Dec 13:02 |
| 6446 | `semio_hub_architect_component` | wasm32-wasip2 | final | ? | 1 | 28 Dec 02:01, g1-m02 |
| 5852 | linker of `semio-s-artifact-sourcing-curation-editor-tests` (started past our launcher, very likely like the runs from the second copy `~/t/s26`) | host | link | none | 2 | 28 Dec 02:05, g1-m06 |

## New on 28 December, from worker-readiness's recorder

| MB | Unit | Machine | Time | Age | Free then |
|---|---|---|---|---|---|
| **8977** | `semio_os_mcp_plugin_runtime` | g1-m20 | 02:35:00 | 89 s | 2.8 GB |
| 8649 | the same | g1-m21 | 02:31:57 | 165 s | 3.6 GB |
| 8131 | `semio_hub_architect_component` | g1-m02 | 01:50:04 | 150 s | 2.8 GB |

Records come every few seconds, so the real peaks may be higher. Each time one single `rustc`, not the linker.

**So the first real candidate is `semio-os-mcp-plugin-runtime`:** a library, up to 9.0 GB, seen on several machines over a week.

What is known about it:
- **Its own source is small:** 3,841 lines in 23 files, tests included (own limit: 4,000). The size does not come from its text. Probably from generic code of its dependencies (`semio-plugin-host`, `semio-os-kernel`, …) that is only generated here; NOT proven. 351 CPU seconds in 131 s: about three threads work, so several parts are generated side by side.
- **It is built when an AI session starts its MCP server** (`dev mcp stdio os`): on g1-m20 the cargo process belonged to such a server, 27 minutes old. So a change below it can cost EVERY machine that opens an AI session this one compile.
- **The booking is too small, but larger than first written here.** For the step on g1-m21 the guard's own record names a grant of 5,184 MB (`lastAlarms`, 02:29:57), used up to 8,649. The 2,048 MB first reported came from the published list of g1-m20, from a grant `command` that measured 7,700; that is probably an outer grant over the same processes, not the one of the step. What g1-m20 booked for the step itself is not known (the server above it: 5,652).
- **The guard did not end it.** g1-m21: suspended once at 02:29:57 (swap), resumed, 0 cancelled; the step ran at least 230 s and its cargo run went on afterwards. g1-m20: 0 suspended, 0 cancelled, seen for at least 146 s. The 44 alarms of the hub are all `report` for a `remote-unit`: only reported, nothing ended. So "it never finishes, therefore it is never in the cache" does not hold. A successful end is likely, the exit code is not recorded.
- **Two peaks per run:** about 7 GB in the first minute, 8.6 to 9.0 later, then falling to about 4 to 5 GB.
- **Who started the builds (worker-readiness, from its records):** g1-m20: cargo run of `dev mcp stdio os`. g1-m21: very likely the same, it was the only cargo run in the record while the unit was compiled, 14 minutes old, beside a server 16 minutes old; the direct chain is not shown. g1-m06: the same kind of cargo run (530 MB), this crate not seen there.
- **`semio_hub_architect_component` on g1-m02 has another origin:** `bun 📜️script.ts dev browser-describe architect --snapshot-root=.l/3f08/c/205b07b81843`; both commands name the same snapshot. So it needs its own answer, the one for AI servers does not reach it.
- **Why no machine finds the finished crate in the shared cache is OPEN (remote-cache-exec, corrected 02:55).** Read: limit about 1.3 GB per file and entry, no rule found that names the crate. Tested with a small library and a fake compiler: the source folder is not in the key; a dependency whose bytes differ per folder could still split it. One publication on 26 December worked. NOT measured: the size of the finished library; NOT asked: the fleet's index. The guess "its text changes daily, everybody is too early" fits 36 of the hub's 44 builds on 20 and 21 December, no more. What settles it: the event files of the unit cache on g1-m20 and g1-m21 (key, and miss, refused or oversize); asked of worker-readiness.
- **Now better known (03:00): every build had a new text.** worker-readiness saw THREE builds: g1-m21 02:29, g1-m20 02:33 and g1-m20 again 02:43 (peak 9,348 MB), their results most likely stored each time, all misses "new". On the hub's tree five files of `💻️os/🔨️modules/🔌️plugin` changed at 02:36:48, between the two builds of g1-m20. Below this crate lie **564 crates with 6,562 files**; 38 of them were last changed today before 03:00, 459 yesterday (last change of each file only, so the true number is higher). So the cache does its work; the crate hangs on too much. Not shown: the two keys side by side.
- **The generic code is confirmed by our own settings:** `.cargo/config.toml` says at this package "Native turn decoding specializes its generic record machines in the plugin runtime" (`opt-level = 1`, no incremental, no debug info). The other decoder packages run at `opt-level = 3`.
- **425 MB on 26 December (hub, key `12ecd6b6747b`):** about 21 seconds of pure compile time after waiting. Probably a check without code generation, not a cheaper profile; the arguments are recorded only as a checksum, so NOT proven. If so, nearly all the memory goes into code generation.
- **So its weight comes from two sides:** how much memory one build takes, and how often its text changes. A thin crate with fixed types in front would help with both, if the daily changes lie in the parts it hides. To be looked at together.

Next, in this order: (1) measure what it generates (`-Zprint-mono-items` or `-Ztime-passes` need a special compiler; first try fewer codegen units on one machine at night); (2) only then decide between splitting, moving generic code into a non-generic function below, or fewer codegen units; (3) independent of that: book it with its measured peak, and take it from the shared cache instead of building it on every machine.

## Candidates: crates for which the build broker once PREDICTED more than 3 GB

> **These are predictions, not measurements. Do not split a crate because of this list.** The broker leaves the expected peak when it refuses a unit or asks for more memory; for unknown units it is guessed from their lines of code or the ceiling of their class, and the largest value ever left stays. Measured so far: 5,224 compiler runs in the unit cache (largest 3.2 GB, 99 of 100 below 0.8 GB) and single steps seen by the memory guard (7.1 and 5.4 GB on the hub, 6.0 GB on g1-m10), whose crates are not named here.

28 December 2026. Source: the peak list of the capacity gate on the hub (`cargo-peak-hints`, 2,619 crates); 99 of 100 stay below 3.1 GB. **Most figures are from 10 to 15 December; a crate split since then may be smaller now.** The unit cache holds newer measurements for only five of them, all far smaller, perhaps because another part of the crate was measured last.

A Mac with 16 GB has about 6 to 7 GB free when it is quiet. If the first six really needed that much, they would not fit there.

| Predicted MB | Left on | Crate | Newer measurement in the unit cache | Folder |
|---|---|---|---|---|
| 8123 | 10 Dec | `semio-s-artifact-stdio-semio` | none | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/📦️packages/🦀️rust` |
| 7872 | 12 Dec | `semio-s-artifact-fem-3d-editor` | none | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust` |
| 7344 | 12 Dec | `semio-s-artifact-fem-2d-editor` | none | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust` |
| 7149 | 12 Dec | `semio-s-artifact-procedural-3d-io-sqlite` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📦️packages/🦀️rust` |
| 7106 | 12 Dec | `semio-s-artifact-procedural-3d-retained-source-laws` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust` |
| 6460 | 12 Dec | `semio-s-artifact-procedural-3d-set-widget-input` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎚️set-widget-input/📦️packages/🦀️rust` |
| 6147 | 12 Dec | `semio-s-artifact-procedural-3d-editor-panels` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust` |
| 5876 | 11 Dec | `semio-s-artifact-stdio-pdf` | none | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/📦️packages/🦀️rust` |
| 5777 | 13 Dec | `semio-renderer-wgpu-host-winit` | none | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎪️host-winit/📦️packages/🦀️rust` |
| 5726 | 12 Dec | `semio-s-artifact-procedural-3d-geometry` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust` |
| 5251 | 12 Dec | `semio-s-artifact-procedural-3d-transforms` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️transforms/📦️packages/🦀️rust` |
| 5184 | 13 Dec | `semio-renderer-wgpu-engine-attach-tests-2` | none | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪜️engine-attach-tests-2/📦️packages/🦀️rust` |
| 4690 | 13 Dec | `semio-os-mcp-dispatch` | none | `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/📦️packages/🦀️rust` |
| 4126 | 12 Dec | `semio-s-artifact-procedural-3d-editor-unit-tests` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🧪️tests/🔬️laws/📦️packages/🦀️rust` |
| 4096 | 10 Dec | `semio-framework-repo-mcp-front` | 3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/📦️packages/🦀️rust` |
| 4096 | 26 Dec | `semio-framework-repo-graph-producer` | 75 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/📦️packages/🦀️rust` |
| 4096 | 15 Dec | `semio-build-scheduler` | none | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust` |
| 4053 | 12 Dec | `semio-s-artifact-procedural-3d-mutations` | none | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust` |
| 4004 | 13 Dec | `semio-os-kernel-db` | none | `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/📦️packages/🦀️rust` |
| 3573 | 12 Dec | `semio-s-artifact-stdio-xlsx-base-model` | 98 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust` |
| 3572 | 25 Dec | `semio-framework-print` | none | `🧰️framework/🛍️products/📓️print/📦️packages/🦀️rust` |
| 3391 | 13 Dec | `semio-os-flow-host` | 124 | `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️rust` |
| 3123 | 11 Dec | `semio-s-artifact-fem-2d` | none | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/📦️packages/🦀️rust` |
| 3119 | 15 Dec | `semio-s-artifact-fem-3d` | none | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/📦️packages/🦀️rust` |

By group: stdio 3 (largest 8123); fem 4 (largest 7872); procedural 3d 8 (largest 7149); renderer 2 (largest 5777); other 7 (largest 4690).

Next: measure them anew, one after another, on a machine with 32 GB or more, before anybody splits one.

## g1-m06, answered 28 December 02:50 (worker-readiness)

The cargo runs past our launcher come from a second copy of the repo, `~/t/s26` (seen 02:20 to 02:47, up to 4.3 GB: `cargo build --locked --manifest-path t/s26/🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml …`). Cargo reads `.cargo/config.toml` from the folder it is started in, not from the one of the manifest; so started elsewhere none of our settings apply. Likely, not proven, since the record shortens paths. The guard of g1-m06 enforces since about 02:26 and has ended two unbooked runs of 5.0 and 5.2 GB.
