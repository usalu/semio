# ✂️ Split of `semio-os-flow-host-core` → new lower crate `semio-os-flow-host-vocabulary`

H = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host`. Nothing was compiled or tested.

## Seam
Everything that takes data instead of the host: typed errors + shared payloads + domain projection (`⚠️errors`), port rules (`🔌️ports`), widget size (`📐️widget-size`), palette merge (`🛍️host-catalogue`), domain authoring plans (`🧭️domain-plans`), and the pure document projections cut out of `impl FlowHost` into `📚️vocabulary/🪞️projections` (`flow_dag_snapshot`, `flow_seeds`, `flow_tree`, `flow_tree_from_dag`).

## Sizes (measure.ts, wasm32 = host)
| crate | before | after |
|---|---|---|
| host-core, all features | 255061 B, 4106 lines, 27 files | 212253 B, 3505 lines, 21 files |
| host-core, no features | 4089 lines | 3488 lines |
| host-vocabulary | – | 45810 B, 651 lines, 8 files |

## API
- host-core re-exports an explicit list: the previous public surface, including module `ports`.
- Delegates kept: `FlowHost::project_seeds`, `project_tree`, `tree_from_dag` (signatures unchanged).
- `pub(in super::super) FlowHost::raw_dag_snapshot` is gone; its 4 callers use `flow_dag_snapshot`.
- `pub(super)` → `pub`: `deduplicated_loaded_widgets`, `widget_has_declared_port`, `widget_has_output`, `widget_has_input`, `resolve_synapse_port`, `first_output_port`, `first_input_port`, `FlowAuthoringPlan::apply` (docstrings added).
- Side effect: those helpers are now also reachable as `semio_os_flow_host_core::ports::*`.
- External callers need no edit: they use `semio_os_flow_host_core::…` names that are all re-exported.

## Tests and manifests
- Errors and ports unit tests move with their files (dev-deps copied). The domain-plan laws need `FlowHost`, so host-core mounts them as `domain_plan_laws` (test path changes).
- host-core drops `semio-framework-graph-manifest`, and dev-deps value-clone-source-testing, trace, serde_json (only the moved code used them).
- No testkit feature needed: no moved code is gated on it.

## For the coordinator (not done)
1. Root `Cargo.toml` members: `H/📚️vocabulary/📦️packages/🦀️rust`; `Cargo.lock`; `📋️build-owners.json` if it lists crates.
2. Profile `📋️constraints/🔣️.json` gives host-core opt-level 2 (twice); vocabulary needs the same, and the generated profile fixtures follow.
3. The wgpu wasm-compiler test fixture lists the crate closure (`semio-os-flow-host-core` at ~line 1069); add vocabulary if that fixture is meant to mirror the live graph.
4. `🌊️flow/🎁️browser-package/…/📜️script.ts` test list never ran host-core, so I did not add vocabulary.

## Unsure / not verified
- Compilation, trait resolution and derive expansion (`RetireOwned` in the new crate) are unverified; identifiers and imports were checked by `check.py` only (glob imports of the old crate are not expanded by it).
- check.py reports 5 imports in the old root it sees no textual use of (`infinite`, `RetirementCursor`, `ColdRetire` (trait, used by method), `flow_extension_changes`, `os_spr`); they predate the split and were left.

## Files (under `tree/`; hashes in `bases.txt`, unchanged-but-remounted files in `watched.txt`)
- new: `H/📚️vocabulary/{🦀️.rs, 🪞️projections/🦀️.rs, 📦️packages/🦀️rust/{Cargo.toml, 📋️project.json}}`
- edited: `H/🧱️flow-host-model/{🦀️.rs, 📦️packages/🦀️rust/Cargo.toml}`, `H/🔌️ports/🦀️.rs`, `H/✏️host-authoring/{🦀️.rs, 🧭️domain-plans/🦀️.rs}`, the three `H/🌳️host-evaluation-history` files (dag-sync, seeds-outputs, evaluation-steps).
- If a base hash no longer matches: refresh the copies from live and rerun `python3 split.py` (it covers the edited files; the new root and new manifest are hand-written), then `python3 check.py`.
