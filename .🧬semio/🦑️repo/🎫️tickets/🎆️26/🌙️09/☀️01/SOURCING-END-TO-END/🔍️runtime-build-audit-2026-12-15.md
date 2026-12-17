# Sourcing Runtime and Build Audit

## Entrypoints and prerequisites

- `🌎️hub/🧩️compositions/🪵️sourcing/🦀️.rs` registers the `sourcing` plugin, its curation artifact, editor and viewer mutation rosters, activation on the artifact kind, isolated execution, and the required `artifacts.write` capability. The editor and viewer are separate app crates in the sourcing composition workspace.
- `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml` owns the composition, editor, viewer and component crates. It requires Rust 1.95 and its component is built for `wasm32-wasip2`; use the repository build ingress, its configured Cargo profile and toolchain provisioning rather than starting Cargo directly.
- The authored browser contribution supplies a browser entry and Vite configuration. The dev-route test checks that discovery reaches `bootFrameworkOsDev` and `specificOsDevBuildInventoryV1`, and that the generated playground catalog admits the sourcing editor and all three module extensions. These are structural checks, not a running browser proof.
- `repo show projects --language=en` failed on this host because no serving copy of a sealed graph generation was published. Project-graph-backed build or launch commands may therefore need graph service recovery; the diagnostic suggests `repo graph --graph-policy=fresh` when the host is calm.
- Host capacity was contended during this audit; even lightweight tool-registry calls waited for admission behind other work. Coordinate expensive component builds to avoid duplicate work.

## Verification matrix

| Layer | Existing check or required exercise | What it establishes |
| --- | --- | --- |
| Route and catalog | `repo test-file -- ✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🟦️.ts` | Manifest discovery, contribution entry/config, editor default and beams/windows/slabs dependency closure. |
| Composition ownership | `repo test-file -- 🌎️hub/🧩️compositions/🪵️sourcing/🧪️tests/🟦️.ts` | Independent Cargo workspace, component pass and profile ownership; compares TOML parsing with a third-party parser. |
| Plugin surfaces | `🌎️hub/🧩️compositions/🪵️sourcing/🧪️tests/🔬️surface/🦀️.rs` through its owning repo test target | Editor/viewer share dialect, viewer cannot mutate, both register for the same member. |
| Artifact behavior | Curation unit, format-law, SQLite snapshot and history-acceptance suites under `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🧪️tests` | Artifact, serialization and history behaviors independently of browser launch. |
| Live build and boot | Build the sourcing component and extensions through repo, launch the sourcing dev variant and load port 6081 | Proves compilation, component delivery, registration and actual browser startup. |
| Interactive round trip | Open a curation document; exercise Pool, Curated and Preview, add/edit/remove and undo/redo; save and reopen | Proves UI commands reach artifact mutations, projection and persistent IO; check viewer read-only behavior. |
| Extension data | Exercise beams, windows and slabs independently and together in the running editor | Confirms contributions are loaded and usable, beyond catalog presence. |

The structural suites do not substitute for the live build, browser interaction and persistence round trip. Rust baseline was not rerun in this audit to avoid duplicating the concurrent workflow investigation. The composition ownership test passed 2/2 (17 assertions) through `repo test-file`, with its 342 input files unchanged on the live tree. The route baseline passed 3/3 in the coordinating lane.

The December 14 coordination plan records launch 79 still compiling at session halt, without a completion receipt found in the ticket root or generated root. `repo serve list` reports `sourcing-native-dec14` failed on an overlay-volume permission error; it does not identify that launch. The December 14 Rust report records the curation suites passing apart from `editor_commands`, which had 16 host-receipt compilation errors; the three extension suites passed two tests each and composition passed 3+1. These historical results do not prove the current tree.
