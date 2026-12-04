# Sourcing Wasm Member Dependency Audit

## Evidence

The captured canonical first Wasm graph is `.cache/b/r/m/components/runs/wSc6DzO/l/unit-graph-prototype-00-lean.json`: root 441 reaches 969 units. Its shortest dependency paths to the queued expensive members are:

- 441 `semio_hub_sourcing_component` → 440 `semio_hub_sourcing` → 690 `semio_s_artifact_stdio_semio` → 721 `semio_s_artifact_stdio_semio_cad_member` (reported queue estimate 1,877 MB).
- 441 → 440 → 690 → 748 `semio_s_artifact_stdio_semio_flow_member` (1,357 MB).
- 441 → 440 → 690 → 774 `semio_s_artifact_stdio_semio_kit_member` (1,713 MB).

These are graph edges, not inferred imports. Root 690 is independently reached through editor 442, viewer 443, and curation 636 as well as directly from 440; its other direct parents include curation domain 637, examples 638, inferences 639 and tests 642. Removing only the direct composition dependency cannot sever the others.

The Semio artifact root `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🦀️.rs:154` defines `SemioMembers` and `SemioMembersOpen` as a closed enum over all 18 typed members; cad, flow, kit occur at lines 159, 162 and 165. The same file provides create/open factories and local model admission around lines 178–204, while also owning format declarations, registration, schema and editor/viewer exports. Sourcing editor `🌎️hub/🧩️compositions/🪵️sourcing/🗃️apps/✏️sourcing-editor/🦀️.rs:9` and viewer `🌎️hub/🧩️compositions/🪵️sourcing/🗃️apps/👁️sourcing-viewer/🦀️.rs:9` both instantiate their `VcsArtifactApp` with that full fleet. This is a real runtime requirement of those current concrete types, not merely an unused manifest entry.

## Proposed ownership boundary

Separate the schema/format-facing Semio API from a full-dialect member fleet crate. Put the 18-way closed roster, its create/open factories and model-specific admission wiring in the fleet layer; let Sourcing's editor and viewer explicitly select the full fleet at their composition boundary. Move consumers that need only schemas, descriptors or formats to the narrower owning interfaces. Keep all 18 members, declarations, conversions, persisted schema bindings, and editor/viewer behavior in the complete app. Avoid making a smaller fleet or omitting dialects as a performance shortcut. The actual dependency use at each consumer must be checked while implementing the split, including curation subcrates and model admission.

This reduces coupling and avoids compiling/rebuilding the member fleet for schema/format-only consumers; it does **not** make a full Sourcing build skip these members, nor establish a peak-memory or wall-time improvement for the full initial build. Reducing that peak needs a separately measured implementation boundary or scheduling improvement, with behavioral tests for every dialect and member open/create path.

## Graph-cut estimate and limits

As a purely structural counterfactual, traversing the captured graph after suppressing only the 18 edges from unit 690 to its member units leaves 951 of 969 units reachable; exactly 18 units disappear, one for each member. Their transitive dependencies remain reachable through other edges. This is the exact effect of that edge cut in the captured graph, not a valid Cargo build, not a measured runtime improvement, and not an estimate of units eliminated from the full-featured Sourcing application. A successfully separated schema-only consumer could avoid at least these direct 18 member units only if it has no independent fleet dependency; its real graph must be measured after implementation. No production files were changed and no build was run.


## Actor decoder dependency in the live retry

The `wI7YG2Q` retry showed 233 unreported build units with one remaining node whose dependencies had completed, `semio_plugin_actor_input_decoder`. It had 232 pending transitive dependents. The current CAD path enters through the Semio format base, whose unconditional plugin facade dependency pulls in reactor context, actor input, and the decoder. The Sourcing executable and editor also directly use the facade.

The Semio base's compiled plugin references are `semio_written`, which uses the existing kernel ComposerEntry reexport, `natural_mount_refusal`, which uses MediaError, and `SemioConversion`, which uses the typed ArtifactDeclarationBuilder. The exported `semio_natural_file!` macro also refers to plugin contracts in consuming crates. Reducing the base's dependency therefore requires moving registration and the codec and refusal integration to the composition owner, with narrow kernel or media contracts for the remaining foundation API. Preserve the existing typed handle and reactor authority in actual composition. Verify fresh Cargo graphs to catch alternate paths from CAD, kernel dependencies and unified features, and run the same dispatcher and mount behavior tests before measuring critical-path time. This is a proposed ownership refactor; no output, proof or runtime interface was changed by the audit.


## TXT test-labelled crate in the runtime graph

At the 44-unit Sourcing retry checkpoint, the TXT test-labelled library was compiling and had 15 pending transitive dependents. Cargo's current graph has exactly one direct runtime parent, the TXT artifact library. Its unconditional regular dependency is necessary in the current structure because the TXT artifact reexports its production apps, artifact definitions and contributions, engine, IO, editor and viewer. The crate name and directory do not establish that it is test-only. To remove the runtime edge, first place those production definitions with their owning format or composition modules and verify their public reexports and mounts. After that, verify a current runtime Cargo graph and run TXT behavior tests. Depending directly on the schema is an option for a consumer that only reads the schema. No dependencies were edited.
