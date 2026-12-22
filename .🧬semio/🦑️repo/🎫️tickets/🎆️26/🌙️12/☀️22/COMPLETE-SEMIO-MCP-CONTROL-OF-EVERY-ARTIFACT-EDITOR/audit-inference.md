# 🔎 Audit: inference definition, declaration, and compute-on-read (read-only)

Scope: read-only. No source edits, no builds, no modifying git commands. Paths are relative to `/Users/ueli/Documents/semio`. MCP crate = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp` (abbrev. `MCP/`).

## 1. Definition and declaration path

- **Row type:** `DeclaredInference` (`MCP/💡️inference/🔖️declared-inference/🦀️.rs:11-29`): owner, artifact kind, inference schema, versions, contributor, `depends_on`, optional payload contract.
- **Descriptor → row:** `declared_inferences_from_descriptor` (`…/🔖️declared-inference/🦀️.rs:67-68`) reads `contributions.inference_services` plus `contributions.artifact_contributions[].inferences`.
- **Descriptor source:** `load_package_descriptor` reads `<owner_root>/🔣️.json` (`MCP/🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:263-275`). Owner roots come from the native catalog `cratePath`. Installed model descriptors take precedence, with the authored declaration as fallback (`…/🦀️.rs:263-268`).
- **Roster:** `declared_inferences_for_workspace` (`…/🔖️declared-inference/🦀️.rs:108`) → `compute_declared_inferences_for_workspace` (`:139`). Plugin discovery is catalog-gated: `catalog_plugin_ids` (`MCP/🏠️workspace/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs:147`). Extension contributions are added only if their host artifact kind is owned by a reachable package (`…/🔖️declared-inference/🦀️.rs:80-92`). A hub workspace reads authenticated selections instead.
- **Tool registration:** `register_inference_tools` (`MCP/💡️inference/🛠️tools-and-resources/🦀️.rs:119-134`).
- **Guest export:** plugin source builders `.inference_services(...)`, e.g. gis `🌍️gis/🗿️artifacts/🗺️gismap/🪪️artifact-declaration/🦀️.rs:112`, procedural `🌀️procedural/🗿️artifacts/🧊️generation3d/🦀️.rs:63`, stdio `🗄️stdio/🗿️artifacts/🧊️gltf/🦀️.rs:82` (service list at `:94`).
- **Committed descriptors with inferences:** only cad (`📐️cad/🧩️extensions/🏢️aec-building/🧩️component/🔣️.json`) and flow (`🌊️flow/🧩️extensions/📐️brep/🧩️component/🔣️.json`). The `inferences` arrays are at `:54` and `:107` in the cad file; flow has one `inferenceSchema` entry.

## 2. Sweep (all 36 plugins under `✏️s/🔌️plugins`)

Scripts and output: `sweep-inference.py` in the ticket folder. Source signals were then refined with `.inference_services(` (runnable service) vs `.inferences(` (schema contract), excluding tests and fixtures.

Live roster (`inference_list`, total 76, verified this session): gis 1, procedural 1, stdio 67 (by subtraction), wfc 5, cad 1, flow 1.

| Plugin | Artifact kind(s) | Runnable services in source | Declared in descriptor | Visible in live list |
|---|---|---|---|---|
| 🌍 gis | s.gis.gismap | 1 (`:112`) | no committed `🔣️.json` found | yes (1) |
| 🌀 procedural | s.procedural.generation3d | 1 (`:63`) | no committed `🔣️.json` found | yes (1) |
| 🗄 stdio | s.stdio.gltf (+ many kinds) | 1 builder, 65+ ids | no committed `🔣️.json` found | yes (67) |
| 🀄 wfc | s.wfc.{bitmap,grid2d,grid3d,wfc2d,wfc3d} | table at `…/🔲️grid2d/🏅️standards/🔖️1/🦀️.rs:55` (grid2d only checked) | no | yes (5) |
| 📐 cad (extension) | s.cad.cad | contributed via descriptor | yes | yes (1) |
| 🌊 flow (extension) | s.flow.flow | contributed via descriptor | yes | yes (1) |
| 28 other plugins | many | 0 | n/a | no |

The other 28 plugins contain 1–54 `.inferences(` schema contracts each (norm 15, stdio 54 in total, trinity 2, fem 2, space 2, puzzle 3, and about 20 more with 1 each). None registers a runnable service, so none are visible. Non-service derived code also exists (e.g. `🔋️energy/…/🧠️precompute`, `🀄️wfc/⚙️engine/🧠️kernel`). Whether editors call it lazily was not checked.

## 3. inference_get and inference_run

- **inference_get** (`MCP/💡️inference/🛠️tools-and-resources/🦀️.rs:86-115`) never executes. It reads the retained result via `read_retained_guest_inference` (`:75-84`), which returns `None` unless a candidate exists. `None` maps to `inference_not_run_error` (`MCP/💡️inference/🪝️execution-and-job-seams/🦀️.rs:49-58`, NotFound "has no retained result"). The `semio://` resource variant answers `execution_not_wired_error` (`🪝️/🦀️.rs:25-46`, `:31`): "A READ does not spend guest time on its own". So not-computing is a deliberate design choice, not a missing feature.
- **Writers of the retained store:** only run and submit (`MCP/💡️inference/🏃️run-handler/🦀️.rs:203`, `MCP/💡️inference/📤️submit-and-guest-jobs/🦀️.rs:88`).
- **Required run fields** (`MCP/💡️inference/🏃️run-handler/🦀️.rs:41-63`): `revision`, `documentGeneration`, `workUnits` (min 1), `maximumElapsedMilliseconds` (min 1) and a nonempty `cancellationId` are all **required**. The `integer` closure's third argument is a minimum, not a default. `retainedPolicy` must contain exactly five limits (`:12-16`). Tests assert every removal fails (`MCP/💡️inference/🧪️tests/🔬️quick/🦀️.rs:623-627`).
- **Server-side defaults (judgement, not verified):** `cancellationId` can be minted. `revision` and `documentGeneration` could come from the snapshot stamp used in `guest_inference_source` (`🏃️run-handler/🦀️.rs`, ~`:27-33`), but I did not confirm that stamp maps to those counters. Work and time budgets and `retainedPolicy` are deliberately caller-funded (`🏃️run-handler/🦀️.rs:12` comment: "only the native driver can fund them").
- **Compute-on-read:** feasible on existing pieces. The `None` branch in `inference_get` could call `run_guest_inference` (`🏃️run-handler/🦀️.rs:65`, currently `pub(super)`) with server-default budgets. It would block the read and conflict with the "A READ does not spend guest time" rule. A better shape is a job handle via submit, which also gives progress and cancel (required by the immediacy goal). Not prototyped.

## 4. Gaps (not checked)

- No live `inference_run` / `inference_get` calls; nothing was executed.
- stdio count of 67 is by subtraction. `artifact-definition.json` has 68 unique ids; the difference was not diffed.
- Generated owner-root descriptors for gis, procedural, stdio, wfc were not located.
- wfc: only the grid2d declaration table was read.
- Whether editors invoke the non-service derived code (energy precompute, wfc kernel) was not checked.
- Only `🦀️.rs` declaration sites were sampled; no full inventory of the 65 stdio ids vs their kernels.
