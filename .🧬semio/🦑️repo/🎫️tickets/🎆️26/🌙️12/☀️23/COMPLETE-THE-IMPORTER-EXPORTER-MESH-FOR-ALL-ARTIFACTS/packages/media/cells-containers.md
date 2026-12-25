# Containers package: zip and json for home, space, playground (home and space also txt)

State on 2026-12-23: code written, **nothing compiled or run** (the queued local build was stopped, Cargo.lock files await a refresh). `mesh-matrix.py` reports all three artifacts complete, which only means declared and mounted.

Paths are under `✏️s/🔌️plugins/`. "Any" = `🏅️standards/🔖️1/🪆️subsets/✳️any/`.

| Artifact | Cell | State | Editor reach | Proving test (not yet run) |
|---|---|---|---|---|
| playground | export json | written | export choice (en/de) | `semio-s-artifact-demonstrator-playground-editor`: exchange tests, serde_json oracle |
| playground | export zip | written | export choice | same crate, zip crate oracle |
| playground | import json | written, warns about extra members | file open and drop | same crate, third-party file test |
| playground | import zip | written, warns about extra members | file open and drop | same crate, third-party file test |
| home | export json, txt, zip | written; notice: studios not included | export choice (en/de) | `semio-s-artifact-space-home-kinds-conformance`: exchange tests, serde_json and zip crate oracles |
| home | import json, txt, zip | written; json/zip report extra members | file open and drop | same crate |
| space | export json, txt, zip | written; notice: artifact contents not included | export choice (en/de) | `semio-s-artifact-space-space-editor`: exchange tests incl. composer registry |
| space | import json, txt, zip | n/a | - | the index is a Directory read model; rows are created only by the host's creation saga |

## Where things live
- Kinds constants: playground schema `artifact_items`; home `Any🧬️schema/📸️snapshot/🦀️.rs` (lowest crate both users see); space `Any🧬️schema/🦀️.rs`.
- Leaves mounted by `Any🚪️io/🔀️exchange/🦀️.rs` of each artifact; home's leaf mounts moved there from the schema and inferences crates.
- Editor commands: playground and home `✏️editor/🎮️commands/📤️media`, space `✏️editor/🎮️commands/📤️export-document`.

## Not verified
- Compilation and every test of the three crates and of the root/guest crates that re-export them.
- The expected DSL text in the playground and home exchange fixtures (`"dsl"`) was written by hand; correct the fixture if the printer differs.
- Space composer registration against `ArtifactDeclaration`'s ownership check (space sqlite snapshot test builds the declaration).
- Editor manifests, retained-command fixtures and tool-proof admission for the new commands.

## Manifests (dependencies changed)
Workspaces needing a lock refresh:
- `🎪️demonstrator/🗿️artifacts/🎪️playground`
- `🪐️space/🗿️artifacts/🏠️home`
- `🪐️space/🗿️artifacts/🪐️space`
Plus any workspace that builds these crates as dependencies (the `🪐️space` and `🎪️demonstrator` plugin guests).

## Next, once locks are refreshed
`repo cargo --store=shared --configuration=prototype -- test -p <crate> --lib` for the three crates above and `semio-s-artifact-space-home`, `semio-s-artifact-space-space`.
