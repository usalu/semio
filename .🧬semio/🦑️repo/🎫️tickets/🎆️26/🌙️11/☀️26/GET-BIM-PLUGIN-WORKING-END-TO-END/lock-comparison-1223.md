# Lock files that name BIM crates vs manifests (bim-converge, read-only, not cargo-confirmed)

New package entry needed in all three: `semio-s-artifact-bim-model-gbxml-xml` (manifest under `…/🚪️io/📤️export/🌿️gbxml/🧵️xml/📦️packages/🦀️rust/Cargo.toml`; same entry as you wrote in the model lock).

| Lock | Missing |
| --- | --- |
| `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock` | package `-gbxml-xml`; `-gbxml` -> `-gbxml-xml` |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` (also names BIM crates) | package `-gbxml-xml`; `-gbxml` -> `-gbxml-xml` |
| `🌎️hub/Cargo.lock` | package `-gbxml-xml`; `-gbxml` and `semio-s-artifact-bim-model` -> `-gbxml-xml`; `-move-storey` -> mut-any-160, -170, -173; `-commands` -> mut-any-139, -94; `-bim` -> `-authored` |

Not BIM, seen on the way, not mine: `🌎️hub/Cargo.lock` and `✏️s/Cargo.lock` lack block-plugin hubs entries (`semio-s-plugin-block-hubs`) and a few stdio/process/energy edges.
The check skips optional dependencies (so e.g. `-families-tests` -> quantities is covered only if non-optional). Script: scratchpad `lock.ts` of this session.
