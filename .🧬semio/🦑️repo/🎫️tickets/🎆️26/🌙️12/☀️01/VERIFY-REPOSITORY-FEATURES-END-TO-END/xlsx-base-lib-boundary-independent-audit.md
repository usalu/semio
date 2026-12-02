# Base XLSX Library Source Boundary Audit

The captured first and consolidated `--lib` attempts stop at the first excess: 33/32 files and 222,565 bytes (snapshot `6d225cfa8a56`), then 33/32 and 230,961 bytes (`64579f5a7e80`). These are prefix counts, not full closure totals: deleting one reachable source does not establish that the rest fits. Both failures precede compilation; live files changed during both runs.

An independent read-only traversal of the current library root follows explicit `#[path]` file references and literal `include_str!` / `include_bytes!` references, with test modules included. It finds **32 unique files, 226,544 bytes** below the Base directory, with no missing literal paths. This is a lexical approximation, not the repository parser or a sealed Cargo unit graph; implicit modules, macro expansion, cfg semantics, manifest accounting and the changing worktree can change the true admission count. It excludes the standalone mounted integration target and its fixture. The 32 include eight literal assets (six JSON fixtures, a DSL, and an XLSX), so counting Rust files alone is insufficient. Repeated includes are deduplicated.

The first mounted module and its JSON add two files to the pre-existing library closure. Inlining removes the module file but retains the fixture; the unchanged first-excess count follows naturally if more than 33 were reachable, rather than proving removal had no effect. The present lexical count at the cap leaves no file headroom, and it does not prove `--lib` admission succeeds. Moving the mounted smoke into its own integration target removes its source and fixture from the library closure, preserving existing unit tests; verify with a managed `--lib` run separately, since integration admission does not prove library test admission. If it still exceeds the cap, obtain the full repository parser roster and reduce the existing closure without disabling tests or hiding literal inputs; do not raise or bypass the gate based solely on these prefix counts.

## Current lexical roster

Paths below are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`; sizes are bytes at this read.

- `✏️editor/🎚️config/🧬️schema/🦀️.rs` — 343
- `✏️editor/🎭️modes/✏️edit/🦀️.rs` — 1456
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs` — 11084
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs` — 8944
- `✏️editor/👥️presence/🧬️schema/🦀️.rs` — 349
- `✏️editor/📋️clipboard/🦀️.rs` — 22150
- `✏️editor/🦀️.rs` — 45565
- `✏️editor/🧪️tests/🔬️unit/🦀️.rs` — 38645
- `✏️editor/🧪️tests/🧫️fixtures/🌐️canonical-cell-text/🔣️.json` — 1240
- `✏️editor/🧪️tests/🧫️fixtures/🌐️cell-text-display/🔣️.json` — 1210
- `✏️editor/🧪️tests/🧫️fixtures/📊️sheet-grid/🔣️.json` — 3088
- `✏️editor/🧪️tests/🧫️fixtures/📊️stable-cell-edit/🔣️.json` — 127
- `👁️viewer/🎚️config/🧬️schema/🦀️.rs` — 343
- `👁️viewer/🎭️modes/👁️view/🦀️.rs` — 1568
- `👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs` — 4933
- `👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs` — 8421
- `👁️viewer/👥️presence/🧬️schema/🦀️.rs` — 349
- `👁️viewer/🦀️.rs` — 8165
- `👁️viewer/🧪️tests/🔬️unit/🦀️.rs` — 2023
- `📚️examples/🎬️demo/🖼️assets/📕️example.xlsx` — 2196
- `📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio` — 4899
- `📚️examples/🎬️demo/🦀️.rs` — 755
- `📚️examples/🎬️demo/🧪️tests/🔬️unit/🦀️.rs` — 1367
- `📦️packages/🦀️rust/🦀️.rs` — 7601
- `🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs` — 1403
- `🚪️io/📤️export/🧵️serializers/🦀️.rs` — 1121
- `🚪️io/📥️import/🔁️controlled/🦀️.rs` — 25065
- `🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs` — 1483
- `🚪️io/📥️import/🧩️deserializers/🦀️.rs` — 5864
- `🚪️io/🦀️.rs` — 12428
- `🧪️tests/🧫️fixtures/✍️unchanged-cell-draft/🔣️.json` — 1640
- `🧪️tests/🧫️fixtures/🪟️viewer-cell-window/🔣️.json` — 719
