# Dashboard Dev Registry Audit

The dashboard discovers project manifests and published graph targets, plus playground catalog entries. Registry construction creates one command per discovered target and assigns playground commands the `dev` verb; it does not create a Dev command for every artifact. The command tree projects listed registry commands.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎮️registry/🧶️build-and-derive/🦀️.rs:14-33,59-64`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌳️command-tree/🦀️.rs:45-56`

The existing command-tree law verifies every *listed command* is represented, not that every artifact has a Dev command. The inventory fixture includes graph-only artifacts with check or watch targets; its test does not require Dev for them.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌳️command-tree/🧪️tests/🔬️unit/🦀️.rs:53-68`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📚️inventory/🧪️tests/🔬️unit/🦀️.rs:75-85`

No dashboard was run, and these conclusions are from source inspection, not a test execution. A cross-artifact coverage law and an actual Dev operation for each applicable artifact are needed to establish the requested behavior.

## Catalog census

The current generated `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json` contains 158 rows, of which 147 specify an app. Each row generates a Dev registry command; actual renderer targets and UI visibility were not tested. Of the 53 `📜️artifact-definition.json` files under `✏️s/🔌️plugins`, 52 IDs match an explicit playground app; `s.stdio.idf` does not. This census excludes artifacts declared by other conventions. The IDF source explicitly describes format selection without claiming a generic document editor.

## Alternate artifact conventions

A read-only walk of direct children of `✏️s/🔌️plugins/*/🗿️artifacts` found 102 directories, 49 lacking `📜️artifact-definition.json`; this includes test, inventory and helper directories, so it is not an artifact count. Rust-root artifact declarations establish alternate identities. Examples: WFC grid2d, grid3d and wfc3d explicitly state their IDs and have matching `grid2d`, `grid3d` and `wfc3d` generated app routes. WFC's other direct artifacts have matching explicit `bitmap` and `wfc2d` routes; all three puzzle artifacts have matching `puzzle2d`, `puzzle3d` and `puzzle5d` routes. Generation2d and generation3d likewise have routes, and Process3d has two.

Some routes intentionally omit an explicit app, including `animate`, `architect`, `flow`, `writer`, `vcs`, `sequence` and `playbook`; absence of an explicit app is not evidence that these plugins lack a runnable host. Their artifact app choice requires checking the host's landing-app contract. No additional concrete missing artifact route was established by this survey. The earlier confirmed `s.stdio.idf` exception is in the manifest-defined census.

Fast no-dashboard verification: read the generated playground JSON and compare each authoritative artifact ID or host landing-app ID to its `app` / `pluginId`; then test the registry law and renderer-target check, rather than equating a bare artifact directory with a launchable artifact. Registry fixture checks are in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎮️registry/🧪️tests/🔬️unit/🦀️.rs` (including renderer completeness at 323–330). The inspected shared projection had 158 rows; an independently rendered newer projection may differ.

## Durable coverage

Added a publication suite test that renders the catalog and checks each authored format definition for its app route, with the explicit IDF-to-energy codec composition as the single special case. The focused run `repo tools exec --light bun -- test './✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🧪️tests/🟦️.ts' --test-name-pattern 'every authored format definition'` passed: 1 test, 56 assertions, 17.95 seconds. The broader `repo test-file` and standalone typecheck did not complete in the available interval and were cancelled.

## Playbook procedural extension

The generated plugin descriptor declares extension `playbook-module-procedural`, activation event `s.playbook.procedural`, and dependency on `playbook`. Its component descriptor declares `s.playbook.procedural@1/*#editor`. Playground projection reads declarations from every admitted registry entry, including extensions (`🎮️playground/🔎️discovery/🟦️.ts:163-175`), so the extension Cargo manifest can own its own playground. No extension-owned playground precedent was found in the plugin manifests.

Running the pure runtime closure on current generated registry entries returns exactly `playbook` and `playbook-module-procedural` for either extension or host app-scoped roots; the host consumes the topic the extension contributes. This establishes projected membership, not a successful runtime boot. A route on the extension with its editor app gives direct ownership and avoids modifying the existing host's single app-less playground. Registry catalog ports 6011/6111 and 6029/6129 were unused, and both pairs could be briefly bound on 127.0.0.1 during inspection; machine availability can change.

## Fresh Process3D and publication check

Read-only inspection of `🗑️generated/process3d-dev-fresh-after-native-fix.log` found ongoing native progress: 935 compiled, 164 reused, two running, three waiting, zero of one components staged at 24.5 minutes. The TXT unit had waited 397 seconds, and successive memory-growth requests were admitted immediately; no broker failure was observed. The fresh browser observation timed out before startup. The existing native retry script targets a different inference test and is not evidence for a safe serve retry setting; no change is recommended while progress continues.

The published `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json` contained 160 unique variants when read, including `stdio-idf` and `playbook-procedural`. A direct JSON read/count and unique-variant check verifies the file without running the dashboard; recheck after all writers finish.

## Dashboard Dev registry and launch projection

The generated playground catalogue contains 160 unique variants. Each has a generated plugin owner; 149 declare an explicit app, and all 149 app IDs have a matching published plugin activation event. The 53 direct authored artifact-definition files are covered by explicit app routes or the explicitly composed IDF energy codec. The generated activation-event sweep found no uncovered `s.*` kind; this does not establish coverage of every possible artifact declaration convention. The procedural playbook and IDF routes are present.

Dashboard inventory reads and fingerprints the configured generated playground catalogue (`🎛️dashboard/📚️inventory/🦀️.rs`). Registry construction creates a long-running `playground:<variant>` Dev entry for every catalogue row (`🎛️dashboard/🎮️registry/🧶️build-and-derive/🦀️.rs:59`); command-tree projection expands renderer choices into actionable leaves (`🎛️dashboard/🌳️command-tree/🦀️.rs:45`). The resolver launches the corresponding `@semio-tech/framework-os-dev` target through `repo run`: React and wasm use variant-specific Dev targets and native uses the variant-specific native run target. Web launches get a ready port and optional viewer path; native launches do not get a ready URL (`🎛️dashboard/🎮️registry/🚀️resolve-and-launch/🦀️.rs:169`). The daemon recognizes local printed HTTP addresses for readiness; its integration test demonstrates `http://127.0.0.1:<port>/x` (`🎛️dashboard/🌀️daemon/🧪️tests/🧊️integration/🦀️.rs:797`). A declared route does not establish that its process starts or serves successfully.

Existing command-tree tests ensure listed registry commands appear in its tree, and registry fixture tests check synthetic target availability. The focused catalogue test covers the 53 authored definitions, with IDF as the explicit codec case. Neither proves all 160 live target launches. The canonical build graph was absent at both inspected checkout and machine-state paths, so the generated targets could not be verified against a current graph without a build. No dashboard command or expensive build was run.

## Published descriptor join for default routes

Read-only join of the current 160 generated playground rows with `🔌️plugins.json` and each owner’s component `🧩️component/🔣️.json` found 149 explicit IDs present in their own manifest with matching editor/viewer roles, and 11 app-less rows with an editor in their owner manifest. All owners and crate paths match. For ordinary app-less React routes, `resolveBootPrimaryAppV1` selects the first editor when neither an app nor role is set; these are the actual first editor IDs in the checked-in component descriptors:

- `animate` → `s.animate.presentation@1/*#editor`
- `architect` → `s.architect.program@1/*#editor`
- `dag` → `s.dag.dag@1/*#editor`
- `flow` → `s.flow.flow@1/*#editor`
- `imperative` → `s.imperative.procedure@1/*#editor`
- `playbook` → `s.playbook.playbook@1/*#editor`
- `reasoning-wires` → `s.reasoning.wires@1/*#editor`
- `s` → `s.space.home@1/*#editor`
- `sequence` → `s.sequence.sequence@1/*#editor`
- `vcs` → `s.vcs.vcs@1/*#editor`
- `writer` → `s.writer.writer@1/*#editor`

The `s` variant is host mode: generated host aliases `home` and `studio` each uniquely resolve to distinct `s.space.home@1/*#editor` and `s.space.studio@1/*#editor` through `ShellHost/🪪️host-bootstrap/🟦️.tsx`; its landing editor is `home`. WGPU non-host selection anchors the first manifest app then applies the selected role; each of the ten ordinary default manifests begins with the same editor shown above. The WGPU host path falls back to the first manifest app when the literal alias is not an app ID; that first app is currently the home editor. Thus the current descriptors agree, although the host fallback relies on manifest ordering.

The dashboard resolver builds `repo run @semio-tech/framework-os-dev:dev-<variant>-react-prototype`, `dev-<variant>-wgpu-prototype` for either WGPU web spelling, or `run-<variant>-native-prototype`; renderer and ports are carried by its generated dev environment, and web viewer role can select the configured viewer path. This is a static join to component descriptor manifests, not a verification that a compiled publication matches the current source, that the graph contains every target, or that any renderer starts. No mismatch was found in the inspected declarations, so no correction was staged. No dashboard or build was run.

## Renderer target-name execution law

A standalone Rust build executed the live dashboard launcher’s production resolver for all three listed renderers on all 160 published playgrounds. The graph generator’s separate target-name contract agreed for all 480 routes. This verifies renderer-to-target naming without running a dashboard command. Full graph sealing and actual per-variant starts remain separate. The authenticated current project query still reports no sealed generation. The managed TypeScript route opened the authentic graph context and started first-generation inference, then was cancelled before publication after completing 12 of 5,565 projects in about four minutes. The native scan again refused publication on a stale sweep stamp. The stamp was independently observed to have refreshed later and has a five-minute freshness window. The patched native CLI build remains to be resumed once dev has memory.
