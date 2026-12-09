# Stream C2: VDI 3805 handcrafted workspace (2026-12-07)

Status: DRAFT. Code, fixtures and tests are written; the first compile and test run were still queued in the scheduler when this draft was written. Section "Results" is filled in after the runs.

## Changes
- Deleted the generic five-window shell: `editor/🎭️modes/` and `viewer/🎭️modes/` (modes, layouts, properties and diagrams windows, tests). No legacy kept.
- Moved the model-neutral windows to `editor/🪟️windows/{checks,outliner,viewport}` and `viewer/🪟️windows/{checks,viewport}`; the outliner keeps only `tree` and `collections`.
- New shared `🖐️handcrafted/` at the subset root (editor and viewer mount it with `#[path]`):
  - Modes Sheets (Blätter), Product families (Produktfamilien), Performance (Kennlinien); per-mode desktop, tablet and mobile trees via `Workspace`.
  - Signature windows: sheet selector (Part 1 + sheets 2-100), sheet attributes, variant matrix per product family, characteristic curve drawn with scene diagram-kit primitives (`render_diagrams`).
  - Accessibility: text alternative and table twin per signature window, keyboard through standard rows, status as word plus glyph (never colour only).
  - en and de vocabulary (Blatt, Produktfamilie, Variante, Kennlinie).
  - Editor edits only via `setField`, `insertItem`, `removeItem` (catalogue products, attributes, curve points); the viewer surface emits no commands.
- `create_vdi3805_app` in editor and viewer: `workspace()`, `register_workspace(viewer, &workspace)`, modes, default mode, default layout and named layouts all from that workspace. `workspace()` takes no parameter (as the ISO 16757 sibling); the viewer flag goes to `register_workspace`.
- TS twins: `VDI3805_EDITOR_MODE_IDS` / `VDI3805_VIEWER_MODE_IDS` = sheets, families, performance.
- Stored derived `CatalogIndex` removal landed in one pass: 106 files (Rust codecs, TS/GraphQL/proto twins, JSON schemas, 46 JSON fixtures, 23 `.dsl.semio`) after verifying all base hashes. `Vdi3805Snapshot::index()` derives on demand.
- Viewer dev-dependency `serde_json` added for the fixture test.
- No VDI 3805 README exists, so none updated.

## Tests
- Fixtures: `editor/🧪️tests/🖐️handcrafted/🔣️.json`, `viewer/🧪️tests/🖐️handcrafted/🔣️.json` (modes, windows, signature windows, vocabulary en/de, commands).
- Rust: `editor/🧪️tests/🖐️handcrafted/🦀️.rs` (fixture match, `app_disagreement(false, ...) == None`, 9 named layouts, en/de render, text alternative, table twin, command payload dispatch), `viewer/🧪️tests/🖐️handcrafted/🦀️.rs` (`app_disagreement(true, ...) == None`, no edit commands), updated editor unit and integration tests.

## Results
- `repo limits` on the changed paths: no source file over the limit (largest: editor `🦀️.rs` 571 lines). Workspace-wide output is dominated by unrelated Cargo.toml dev-dependency findings.
- Signature check of every `handcrafted_panels` call site against the API: matches.
- Compile check, test runs, schema generate/docs: PENDING (see below).

## Not verified
- Compilation of editor and viewer crates and all test results.
- `schema generate` / `schema docs` for the index removal.
- Hub composition tests under `🌎️hub/🧩️compositions/📕️norm`.
- The `repo` MCP server was not connected; the CLI was used.
