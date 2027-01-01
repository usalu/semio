# Nest ticket closure inventory

This is a scoped inventory of ticket-reported work, not a proof of the final captured build, a complete diff, or a claim that every file under a directory was changed. The shared tree contains concurrent work; confirm exact current paths and the final accepted release before passing files to `ticket_close`. No generated logs or cache paths are included.

## Existing close metadata

`🎫️ticket.json` has the previous 2026-12-27 `ticket.close` interaction with its explicit `files` array; the following 2026-12-28 interaction reopens the ticket. Its summary describes the earlier delivery and must not be presented as evidence of the current reopened release. From the repository root, the historical list can be read with:

`repo tools exec --light bun -- -e 'const t=await Bun.file(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/🎫️ticket.json").json();console.log(t.interactions.filter(x=>x.kind==="ticket.close").at(-1).files.map(x=>x.path).join("\n"))'`

## Nest-owned clusters

- `✏️s/🔌️plugins/🪺️nest/⚙️engine/◻️planar` and `✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial`: planar and spatial engine and fixtures. Ticket reports include `linear-cooperative-retirement.md`, `spatial-live-pin.md` and `spatial-subset-comparison.md`; the linear retirement report explicitly says the hosted cancellation path was not completed.
- `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d`: 2D schema, editor, 2D inference, Curve example and tests. Specifically documented current files include `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️history-target/🦀️.rs` and its sibling `🧬️mutations/🦀️.rs`; see `history-copy-target.md`, `curved-rails-example.md` and `nest2d-inference-diff-link.md`.
- `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d`: 3D schema, solver integration, editor, viewer and fixtures. See `3d-inventory-cold-bounds.md`, `spatial-linked-solver.md`, `spatial-live-pin.md`, `spatial-subset-default-volume.md` and `nest3d-member-wiring.md`. Artifact root `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🦀️.rs` owns its typed mounted app aliases.
- `🌎️hub/🧩️compositions/🪺️nest`: 2D/3D app fleet, artifact and mutation registration, component and semantic descriptor. See `nest3d-member-wiring.md`, `curve-descriptor-pair.md` and `hub-component-interface-audit.md`.
- `✏️s/🧑‍💻dev/🎭️variants/🪺️nest`: authored development variant, site and assets. The site declaration is `✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🌐️site/🔣️.json`. Its use in a fresh published output requires the release evidence in the final handoff.

## Cross-cutting files with explicit ticket evidence

- Child-dependent command/run policy: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`, and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`; see `3d-child-command-frontier.md` and `child-input-key-linkage.md`.
- SQLite reconstruction owner: `🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🧩️artifact/🦀️.rs`; its 2D caller and fixture are inside the 2D artifact cluster above. See `sqlite-reconstruction-reborrow.md`.
- Document/media source-owner relocation: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media`, and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/🧱️owner`; see `media-owner-boundary.md`. These directories include shared work: include only the reported moves, reexports, dependency declarations and test ownership, not unrelated changes.
- Browser-site witness route: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🏗️run/🟦️.ts` and `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts`; see `browser-site-candidate-routing.md`. Check the final root route and its test owner before including them; generic browser/build changes can be shared with other workers.

## Ticket-owned handoff and evidence

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/nest-release`: release assembly, verification, candidate binding, mounted browser diagnostics and their fixtures. See `nest-release-verifier-audit.md`, `interaction-timing.md`, `german-mounted-diagnostic.md` and `subset-sum-mounted-diagnostic.md` for exact additions and test limits.
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/NEST-PLUGIN-END-TO-END/nest-deliver.sh` and the retained ticket reports/fixtures document delivery and verification. Include individual report paths relevant to the final outcome; do not include `🗑️generated`, caches, temporary logs or outputs.

`hub-norm-workspace-dependencies.md`, Store/backbone, channel, compiler, hydration and generic framework reports document release blockers and shared fixes. They are not automatically attributable to Nest closure solely because they appear in this ticket. Lockfiles are similarly shared and require the release owner’s actual final settlement evidence. Historical reports describe their own source cuts; none substitutes for final mounted verification or a successful current build.

## Candidate supporting repairs

See VITE-CATALOG-ADMISSION.md for the Nest-owned catalog module and fixtures.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪦️deletion-query/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪦️deletion-query/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🪦️deletion-query/🧪️tests/🟦️.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧭️membership/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🪟️window-view-store/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️last-picture/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/custody-unavailable.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🔐️capture/🧪️tests/🟦️.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🚦️document-status/🟦️.ts`
- `🌎️hub/Cargo.toml`

### Split session Vite inventory

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts`
- `✏️s/🧑‍💻dev/🎭️variants/🎥️shooting/🏗️builder/🌐️vite/🟦️.ts`
- `nest-release/local-site-config-check.mjs`

### Shared activation and packed-load protocol

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧵️request-activation/🧪️tests/🟦️.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📨️protocol/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/📨️protocol.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/🟦️.ts`

The active 2D browser diagnostic and fixture paths are listed in live-2d-mounted-diagnostic.md.

### Deferred loading and native site publication

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🔁️deferred/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧪️tests/🎯️selection/native-handoff.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/🧹️shrink/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🧪️tests/🧹️shrink/🟦️.test.ts`
- `✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🏗️builder/🌐️vite/🟦️.ts`

### Browser verification and React drawing port

- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🟦️.ts`
- `nest-release/spatial-canvas-observation.mjs`
- `nest-release/mount-observation.mjs`
- `nest-release/mount-smoke.mjs`
- `nest-release/curve-observation.mjs`
- `nest-release/curve-pointer-observation.mjs`
- `nest-release/german-observation.mjs`

### Resident run readiness and delivery evidence

- `nest-release/live-2d-observation.mjs`
- `nest-release/live-2d-selftest.mjs`
- `nest-release/live-pin-observation.mjs`
- `nest-release/live-pin-selftest.mjs`
- `nest-release/resident-stock-observation.mjs`
- `nest-release/resident-stock-selftest.mjs`
- `paired-browser-generation-audit.md`
- `📝️first-tree-click-audit.md`
- `release-candidate-20261230.md`

### Scoped Pages packaging

- `nest-deliver.sh`
- `nest-release/delivery-check.py`
- `nest-release/assemble.py`
- `nest-release/files.py`
- `nest-release/verify.py`
- `nest-release/verify-route-selftest.py`
- `nest-release/verify-route-layout.md`

### Findings from the installed browser candidate

- `📝️numeric-wire-counts.md`
- `nest-pages-runtime-base-audit.md`
- `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧮️operations/📝️fields/🦀️.rs`
- `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch/🦀️.rs`

### Numeric fixture and local document owner binding

- `numeric-wire-check.py`
- `numeric-wire-counts.json`
- `component-model-route-audit.md`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`

### Post-browser linkage and archive call regression

- `📓️topology-browser-link.md`
- `🔗️browser-link-preflight.md`
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs`
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.cjs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/archive-owner-calls.test.ts`

### Additional verified browser owners

- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts` — updated consumer of the ESM topology owner listed above; `topology.cjs` was removed.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/👇️hover-and-placement/🔶️active-utility/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🕹️shell-store/🎯️window-focus/🟦️.test.ts`
- `📓️world3d-browser-exports.md`
- `📓️packed-protocol.md`
- `browser-custody-export.md`

The numeric parser owners, numeric fixture, document-opening and transfer owners, archive call regression test, topology migration, and drawing barrel are already listed above. The corresponding reports distinguish focused verification from the pending full release checks.

## Fresh mounted stock verification

- `nest-release/live-stock-count.mjs`
- `nest-release/mount-observation.mjs`
- `nest-release/mount-smoke.mjs`
- `live-stock-count-mounted.md`
- `mounted-archive-close-regression.md`

## Portable Pages installation

- `nest-release/deliver.py`
- `nest-release/delivery-check.py`
- `📓️space-candidate-audit.md`

## Native document-media linkage

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📦️packages/🦀️rust/Cargo.toml`
- `Cargo.lock`

## Linear mutation descriptor verification

- `linear-semantic-verbs.json`
- `linear-semantic-verbs-check.py`
- `linear-semantic-verbs.md`

## Hub workspace admission repair

- `🌎️hub/Cargo.toml`
- `browser-custody-export.md`

## 3D gesture projection repair

- `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪛️artifact-editor/🦀️.rs`
- `nest3d-gesture-render-source.md`

## Final browser linkage and startup repairs

- `topology-esm.md` records the ESM topology owner, the new `topology.d.mts` declaration, the removed CommonJS pair and BRep consumer updates.
- `path-bounds.md` records the restored shared 2D affine path bounds and sampled numerical comparison.
- `effect-outsets.md` records Canvas2dHost's restored directional effect bounds and numerical fixtures.
- `native-site-receipts.md` records the browser-site distribution and metadata routing changes that retain authenticated publication and core callbacks.
- `cone-binding.md` records the analytic section's binding to the existing cone owner and the focused fixture.
- `cold-start-progress.md` records the DocumentLibrary localization keys, shell progress adapter and archive-start regression.

## Active Fill and bounded Curve preparation

- `active-fill-and-mounted-acceptance.md`, `fill-lifecycle-contract.md`, `fill-lifecycle-cases.json` and `fill-lifecycle-oracle.py` record current behavior, the lifecycle schema and its executable state contract.
- `curve-paid-frontier.md` records the bounded warm-index preparation work and the remaining retirement and allocation boundaries. This source update landed after the model cut used by the pending browser releases.

## Live release fixes and mounted handoff coverage

- `archive-initializer-native-repair.md` lists the restored ArtifactApp constructor and focused contract regression.
- `section-linkage-repair.md` lists the cone, sphere and solid cutter ownership fixes and the focused geometry checks.
- `rust-gc-active-selection-repair.md` lists the cache selection and custody fixes. The active-store fixture passed; GC through the final custody route remains unverified.
- `spatial-reversed-fit-interval.md` records the spatial placement helper, its two Rust tests and neutral SQLite vectors.
- `3d-instance-limit-refusal.md` and `3d-waiting-page-verification.md` list the localized oversized solve refusal and cross-kind pagination fixtures.
- `nest-release/cold-restore-observation.mjs`, `nest-release/planar-canvas-observation.mjs`, `nest-release/spatial-canvas-observation.mjs`, `nest-release/curve-pointer-observation.mjs`, `nest-release/curve-observation.mjs`, `nest-release/mount-observation.mjs` and `nest-release/mount-smoke.mjs` record the exact mounted diagnostic entrypoints. See `release-candidate-20261230.md` for the actual candidate and modality behind each result.
- `curve-keyboard-focus-diagnosis.md`, `world3d-hover-selection-witness.md`, `linked-target-and-curve-mounted-route.md`, `planar-canvas-mounted-diagnostic.md`, `curve-live-workload-route.md` and `nest-release/loopback-timing-r5r4.md` record mounted coverage and its limits.

## Linked mesh, Curve processing order and live scene geometry

- `linked-mesh-host-implementation.md`, `linked-mesh-example.md`, and `linked-member-integration-law.md` record the new typed linked example, dispatch/assembly and editor/viewer hooks, the member-affecting test and mounted check.
- `curve-priority-current-seam.md` and `curve-priority-engine-implementation.md` record the priority schema, persistence, solve engine, and inspector wiring. The mount runner now includes the `curve-order-live` diagnostic.
- `mesh-late-content-refresh.md` records changes in `World3dHost/🌍️scene-lanes/🟦️.ts`, `World3dHost/🎨️mesh-render/🧱️mesh-parsing-and-residency/🟦️.ts`, and the focused fixture and test. `Interpreter/🖼️surface-views/🟦️.tsx` shares unchanged bodies with the scene host while overlay lanes update. The Interpreter’s existing `🚚️surface-scene-lanes/🟦️.tsx` test now asserts held map identity across a React publication.

- `planar-stationary-hover.md` records the Canvas2dHost local-hover fix in `🗂️layers-session/🟦️.ts`, the `💤️idle-hover` test file and `hover-moving.json` fixture. Nest app-owned hover is a separate pending geometry-bound refresh.
- `linked-member-api-audit.md` records the mechanical checks of the Rust integration law. Its native compilation and mount are pending.

## Stationary application hover

- `nest2d-stationary-hover-implementation.md` records the Nest2D geometry witness and window painter, the Canvas2D host metadata and gesture-lane tests, the neutral digest fixture/oracle, and the mounted Curve diagnostic. It also records the 2D, 3D, and hub lockfile changes and the passed scoped limit check.
- `curve-sparse-quantity.md` records the new stock quantity fixture, Rust dispatch test and passing SQLite check for sparse copy identities and pins. The mounted solver test still needs verification.

## Completion stage, live target checks and shared renderer repairs

- curve-completion-stage.md lists the registry, run core and job changes, their Curve stage fixture and the browser diagnostic with its self-test.
- curve-priority-current-seam.md records the standalone inference schema repair and nest-release/curve-schema-contract.mjs cross-schema Ajv probe.
- stationary-world-hover.md lists the World3dHost pointer guard, stationary bridge files, renderer tests and the round-trip Chromium diagnostic.
- nest-release/curve-structure-research.md, nest-release/live-stock-acceptance-research.md and nest-release/prior-stock-baseline.md record the acceptance observers, neutral fixtures, independent numeric comparisons and baseline limits.
- nest-release/mount-observation.mjs and nest-release/mount-smoke.mjs register the Curve-ready, Curve structure, stationary 3D hover and configured live pin checks. The generated sequenced release runner composes those checks with the exact native, custody and Pages installation stages. See sequenced-release-verification.md.
- The shared pending-picture decoder now has its required 🧬️schema/🔣️.json and 🧪️tests/source-budget.json under ShellHelpers/🫥️pending-picture. Browser link and all 45 targeted renderer tests pass. See 🔗️browser-link-preflight.md.

## WGPU natural-file action completion work

- wgpu-natural-action-route.md records the shared Rust scheduler, typed browser bridge, new natural-picker module, host frame drain, neutral custody/range fixtures, scoped limits and separate compiler-lane limit.
- wgpu-range-custody.md lists the browser range adapter, fixture and focused test. wgpu-multiple-picks.md lists the browser picker command, shared custody and neutral request/response coverage.

## Resident search budgets and mounted pin checks

- `spatial-live-search-budget.md` records the spatial engine and editor budget change, the `live-rules.rs` integration test, the neutral fixture and the standalone native/SQLite check. It includes the expanded `subset-sum` gate and its repository browser baseline.
- `curve-live-pin-observation.md` and `spatial-waiting-live-observer.md` record the separately exercised round-trip checks. The browser runner now requires both.

## Live renderer ordering and native-preview boundary

- `live-interaction-commit-order.md` tracks the shared PluginRuntime commit-order and ShellHost dispatch changes, both neutral fixtures and their tests.
- `texture-encoding-linkage.md` tracks the restored glTF texture signature reader and focused decoder tests.
- The placed-cut sphere preview changes are `sphere-difference.ts`, `sphere-preview-validation.ts`, and the `native-sphere.test.ts`, `sphere-preview-validation.test.ts` and `sphere-preview-validation.json` tests under that folder. The independent physical fixture and malformed worker input regression passed. The egress from the native session is distinct. [Native handoff](sphere-preview-native-handoff.md)
- `target-2d-live-observer.md` records the canvas-raster observer, synthetic browser fixture and its integration into mandatory fresh mounted acceptance.

- The Directory checkpoint-pair framing module now exports its existing bound for the Store worker HTTP observer. The document-check-in module shares its acknowledged-head contract with the observer. [Browser linkage](🔗️browser-link-preflight.md)

- `nest-release/immediate-part-shrink.mjs`, its neutral fixture and evaluator self-test, and the optional mount-smoke and mount-observation wiring cover same-run visible 3D stock shrink and Undo. The opt-in mode is distinct from fresh solver-frame proof. [Stock shrink audit](live-stock-shrink-observer-audit.md)
- The exact sphere native provider, session cursor and component acceptance are tracked by the [native acceptance record](sphere-preview-native-acceptance.md). The renderer validates the physical primitive's sentinel-identified triangle stream without claiming native vertex labels.

- `drawing-workspace-member-repair.md` records the single stale workspace member removal in Draw and confirms where the canvas-pointer tests remain registered.

- `planar-stock-staging-implementation.md` inventories bounded stock and mapped-reuse preparation in the geometry compiled module and both new child modules, the flatten and polygon preparation primitives, and the neutral Rust and SQLite work-order and pin-preservation witness.
