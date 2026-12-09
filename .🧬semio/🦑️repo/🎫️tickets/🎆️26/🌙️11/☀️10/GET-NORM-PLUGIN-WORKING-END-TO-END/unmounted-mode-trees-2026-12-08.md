# Unmounted Mode Trees (2026-12-08)

Scope: every `🎭️modes/<node>/` under `✏️s/🔌️plugins/📕️norm/🗿️artifacts/*/🏅️standards/🔖️1/🪆️subsets/✳️any/{✏️editor,👁️viewer}`.

## Method
- Script `mode-reach.py` (this folder): collects every Cargo target path (`[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]`, default `src/*`, `tests/*`) from all `Cargo.toml` outside `target`, `node_modules`, `.cache` and the tickets, then follows `mod x;`, `#[path]` (including inline `#[path = ".."] mod m { ... }` blocks), `include!`, `include_str!` and `include_bytes!` transitively (60k files reached; 0 unresolved paths inside the norm plugin).
- Cross-check by grep: the only mounts of `🎭️modes/` from norm sources are the `#[path = "🎭️modes/…"]` lines in the editor and viewer `🦀️.rs` (and en1992/en1994 `✏️editor/🪟️surfaces/🦀️.rs`) and they point only at the kept nodes below.
- No `Cargo.toml`, `project.json` or JSON schema lives inside any `🎭️modes` tree. `📋️build-owners.json`, `🔒️dependencies.json`, root `Cargo.toml` and `📋️project.json` hold no path into these trees. The repo-tool test hosts (`.cache/.../hosts`) are generated for `🧪️tests/<case>` roots only, never for mode nodes.

## Deleted (165 files, no inbound reference)
Whole `✏️edit` and `👁️view` nodes (each `🦀️.rs`, `🪟️windows/🧊️viewport`, `🪟️windows/📈️diagrams`, unit tests, `.empty.md` facet placeholders) of norms whose editor/viewer root `🦀️.rs` mounts no mode at all, plus the emptied `🎭️modes` folders:
- `🧱️din4108`, `🏋️en1991`, `⚖️en1990`, `🌬️din16798`, `⚡️din18599` (editor and viewer, 10 files each)
- `📇️iso16757` (editor and viewer, 12 files each)
- `🏭️vdi3805` (editor and viewer, 10 files each)

Leftover sub-mode nodes (1 or 2 `🦀️.rs` each, never mounted; en1992/1993/1994 workspaces now live in norm-root `🖐️handcrafted/`):
- `🏛️en1992` editor: `🏛️members`, `📏️serviceability`, `📐️sections`, `🧰️workspace`; viewer: `🧰️workspace`
- `🔩️en1993` editor: `🏗️members`, `📐️stability`, `🔩️connections`, `🧰️workspace`; viewer: `🧰️workspace`
- `🧩️en1994` editor: `🌉️beams`, `🔩️shear-connection`, `🧱️slabs`, `🧰️workspace`; viewer: `🧰️workspace`

Evidence for each: no `mod`/`#[path]`/`include*` chain from any Cargo target reaches a file inside; the parent `🦀️.rs` mounts only `🎭️modes/✏️edit` or `🎭️modes/👁️view` (or other named kept nodes), never the deleted node; no other reference found.

## Kept (referenced)
- Mounted `✏️edit` and `👁️view` of `🌍️en1997`, `🏛️en1992`, `🔩️en1993`, `🧩️en1994`, `🪨️en1996`, `🪵️en1995`, `🪶️en1999`, `🫨️en1998`, plus mounted sub-modes `🪨️en1996` (`🧱️walls`, `⬇️concentrated`, `🌬️lateral`), `🪵️en1995` (`📏️members`, `🔥️fire`, `🔩️connections`), `🪶️en1999` (`📏️members`, `🔥️haz`, `⚖️stability`). These hold the live windows (`standard`, `viewport`, `diagrams`, signature windows etc.), so they are not duplicates of an editor-root `🪟️windows` today. If en1997 and the others should move to an editor-root `🪟️windows` too, that is a separate refactor.
- Orphan unit tests (16, deleted on the coordinator's follow-up): `✏️edit/🧪️tests/🔬️unit/🦀️.rs` and `👁️view/🧪️tests/🔬️unit/🦀️.rs` of en1992 to en1999. Re-confirmed with a fresh run of `mode-reach.py` (same 60357 reached files, none of the 16 among them; no `mod`, `#[path]` or include points at them). The editor file (identical in all 8 norms) tested `layout()` listing the five window kinds and `definition().id == MODE_EDIT`; the viewer file tested `definition().id == MODE_VIEW`. Neither `modes::edit` nor `modes::view` defines `layout()` or `definition()` any more (they only mount `windows::*`), and the imported `checks`, `outliner` and `properties` windows were removed, so the files could not compile. No move was needed: the default mode and the mode/window/layout agreement are covered by the mounted `🧪️tests/🖐️handcrafted` tests (`default_mode_id`, `app_disagreement`) of every editor and viewer, and the standard checks/outliner/properties windows by the mounted editor `🧪️tests/🔬️unit` tests on `windows::standard`. The emptied `🧪️tests` folders were removed.
- Stale doc comments in `🧩️en1994` and `🪵️en1995` editor `🦀️.rs` (line 5) still say `🎭️modes/✏️edit/🪟️windows/*`. That is correct while the nodes are mounted.

## Other references
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧫️fixtures/🔏️path-emoji-statutes/🔣️.json` lists `…/🏭️vdi3805/…/✏️editor/🎭️modes/✏️edit/🪟️windows/📥️inputs/…` style paths (also wrong emoji `📓️iso16757`, and windows that already do not exist). The test builds a synthetic node set from the JSON and never reads the filesystem, so it was left as-is.
- No docs, `project.json`, nx or schema-catalog entry referenced the deleted paths.

## Not verified
No cargo build was run (tooling reinstall). The conclusion rests on static path analysis only.
