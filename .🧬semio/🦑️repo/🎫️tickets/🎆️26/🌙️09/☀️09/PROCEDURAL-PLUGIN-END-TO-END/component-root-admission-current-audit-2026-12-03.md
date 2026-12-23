# Component Root Admission Current Audit — 2026-12-03

Read-only audit after `whHMH9U` terminal failure; no build, policy override, source change, or process control. The retained snapshot unit graphs define 13 exact root crate IDs below. All graph roots have `crate_types=[cdylib]` and target `wasm32-wasip2`; the precise Cargo package IDs include `@0.1.0` and the snapshot path. A compiler artifact is counted only if its exact target name matches and its output is a WASI `.wasm`, not a host stub.

| Exact Cargo final crate ID | Retained pass final artifact | Current source receipt / matching warm lane | Defensible current <4.8 GB forecast |
|---|---|---|---|
| `semio_hub_flow_component` | none | Existing browser receipt stale: 336 of 8,362 recorded files differ or are missing | none |
| `semio_hub_playbook_component` | none | not established | none; observed broker forecast 6144 MiB and refusal |
| `semio_hub_procedural_component` | none | Existing browser receipt stale: 756 of 9,900 recorded files differ or are missing | none; historical 2,299,218,944-byte RSS is a different LTO-off observation |
| `semio_s_plugin_flow_bim_component` | none | not established | none |
| `semio_s_plugin_flow_list_component` | none | not established | none |
| `semio_s_plugin_flow_brep_component` | none | Existing browser receipt stale: 606 of 4,848 recorded files differ or are missing | none |
| `semio_s_plugin_flow_dictionary_component` | none | not established | none |
| `semio_s_plugin_flow_text_component` | none | not established | none |
| `semio_s_plugin_flow_primitive_component` | none | not established | none |
| `semio_s_plugin_flow_draw_component` | none | not established | none |
| `semio_s_plugin_flow_logic_component` | none | not established | none |
| `semio_s_plugin_flow_math_component` | none | Existing browser receipt stale: 493 of 3,489 recorded files differ or are missing | none |
| `semio_s_plugin_playbook_procedural_component` | none | not established | none |

Scope of artifact finding: all five currently retained `.cache/b/r/m/components/runs/*/l/cargo-prototype-*.jsonl` files were parsed by exact target name: `wlfhduz/00` 8,137 rows, `wq4vBPe/00` 9,706, `whHMH9U/00` 17,477, `whHMH9U/01` zero and `w89gNRk/00` 4,779. None contains an exact root `compiler-artifact`, host or Wasm, nor a `build-finished` record. Thus none is a completed successful pass or verifiable final link. This does not claim that all historical artifacts have been retained or never existed. `whHMH9U` 759 compiled and 319 reused do not establish any root final.

The four browser source inventories were independently SHA-256 compared with the current working tree; missing files count as mismatches. These are existing published module receipts, not proof of matching managed warm-lane compiler receipts. The other nine roots had no corresponding browser component receipt in the inspected `browser/prototype/modules` tree. No matching source-current compiler receipt or retained root final was established in the inspected evidence. Changes can race this sample.

The two managed build telemetry files contain exactly one matching root row: Procedural `prototype+lto-off`, 2,299,218,944 bytes peak RSS and 370,622 ms, key suffix `469ff5e619cd3cd6f634fb29bc752cf7e0bf74fe394c409087b0d5881f9ab76b`. This is not a current exact closure, effective profile, full managed process-tree or source-bound forecast. Existing `exact-component-linker-memory-evidence-2026-12-03.md` and `linked-unit-admission-wait-2026-12-03.md` explain the observed 6144 MiB Playbook reservation, guard and physical margin. No sub-4.8 GB current forecast is established for any root; raw process RSS or available memory cannot substitute for broker admission.

No supported scoped publication can be asserted to advance any root to actual current acceptance from these observations. Existing stale receipts cannot satisfy source-current acceptance, and the retained passes provide no root link to adopt. A supported owner may reuse verified unchanged compiler units in its warm cache, but must establish a current source-bound native Wasm final and receipt; whether a matching cache already contains a reusable final and whether any particular rustc unit will rerun remain unproven. Therefore this evidence does not justify asserting that all 13 must physically relink: it establishes that all 13 lack an identified acceptable current final and need a supported owner to resolve that custody. Capacity must be admitted by the normal broker; no lower forecast or override is justified here.
