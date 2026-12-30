# Browser build graph gate

`rootDevBrowserFreshCapabilitiesV1` in `repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🟦️.ts` recognizes exact `dev browser-build <variant> release` as a graph-independent producer and issues native caller authority. `DevScript` validates the catalog and session and directly invokes the distribution `BuildScript`. The supported commands with current staged prerequisites and verified scoped catalog are `S_DATA_DIR=/@browser repo ./📜️script.ts dev browser-build gis2d release`, followed by the corresponding gis3d command, with `SEMIO_PLUGIN_CATALOG` selecting that catalog. See `MANAGED-STATIC-GIS.md`.

`BuildScript` derives selected artifacts from the contribution and `buildViteArtifact` holds their managed readers before Vite and publishes its owner inventory after success. This producer does not generate prerequisites. GIS declares surface and graph *engines*: the Graph engine is a runtime artifact, distinct from the repository build graph. Missing artifacts still block the build; presence is not by itself proof of correct version or custody.

The bounded native fresh direct task planner in `build/🕸️graph/🦀️rust/fresh_direct.rs` only admits `repo run` with explicit fresh policy, semio tool, dry run and excluded dependencies. `selected_source.rs` seals an in-memory task overlay and rechecks its captured source authority. It is not a general browser-build plan or a durable graph/task receipt and cannot replace a sealed current graph for other consumers. A generation-zero stdout result is not proof of a persisted current graph. No supported route to promote that ephemeral output into such a receipt was found.

No build, graph operation or cancellation was performed during this inspection.
