# WFC Guest Unit Graph Speed Audit

Read-only analysis of `/Volumes/SemioWFC-State/b/r/m/components/runs/wEYxnET/l/unit-graph-prototype-00-lean.json`; it is a point-in-time Cargo plan, not a timing profile. Its single component root reaches 1,029 units. The `semio_hub_wfc` dependency reaches 1,028; `semio_plugin` reaches 726 and `pack` 143, all already inside that hub closure.

Each of five registration branches reaches 1,023 units, with 1,022 common to all five. Each depends on `semio_hub_wfc_apps`, whose closure is 1,022. Investigate whether registration requires that shared all-apps closure before designing per-editor iteration targets; measure cold and warm plans to prove any reduction. These are shared graph nodes, not five repeated compilations.

The graph has 819 package IDs and 1,029 units: 186 package IDs have multiple units, accounting for 210 units beyond one per package. This includes host builds, proc macros, build scripts, feature and target variants; it does not imply 210 redundant compiles. Inventory the repeated high-fan-in variants (serde, serde_core, serde_json each six) before considering feature alignment, retaining required host/guest and build-script separation.

Use the registered Cargo local/fleet unit caches and compare exact source-bound cold and warm receipts for a representative edit; this graph has 778 WASI library units and 241 host units across library, build-script and macro roles. The graph alone does not establish compile time or the cost of any branch.

The running exact-cut guest gave a concrete example after the graph audit. With the actor-input decoder and WIT bridge complete, the guest build admitted `semio_s_artifact_stdio_binary_editor` and spent several minutes compiling it before any final WFC editor links. Measure whether a per-editor iteration target can omit this editor and its serializer closure while preserving actual shared contract and WFC activation behavior. The full combined component remains the place to verify all five registrations together.

