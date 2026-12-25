# 🧩️ Conflicts, part `editor` (✏️editor, 👁️viewer, 🖌️render) in `~/.frz/features1223-r1`

## Resolved
- All conflict hunks: both sides kept. No marker left in the three folders (Cargo.toml not looked at).
- Transient preview: `underlay` keeps proto field 4, the feature's `probe` is field 5 (proto, graphql, JSON, TS, Rust).
- `refresh_scope::checked` stays in `export-commands` (`📤️export-model/📡️scope`); 1223e's plan body carried there.
- Export notice order: report, lossy notice, name language (1223e order; gbXML follows).
- Feature's removal of the `cursor-keys` commands stays (host keyboard cursor).

## Decisions beyond the hunks
- Keys bound twice after the merge; 1223e's stay, the feature moves: spot-coordinate alt+shift+k, spot-slope alt+shift+s, insulation alt+shift+i, detail-component alt+shift+m, break-line alt+shift+x, foundation alt+shift+t, hideInView alt+shift+h. Label texts updated; `tagUntagged` text now says Alt+G (its real key). 109 bindings, none twice.
- Utility unit test: accepts `alt+shift+`, section list includes the feature's annotation tools.
- Added the missing ribbon group label `utility_group_underlay` (en, de).

## Checks
- `rustfmt` parse of the edited Rust files (nightly-2026-07-20) passes; transient JSON parses. TS, proto, graphql not parsed by a tool.
- Line-level scan of the `both` files: no 1223e or feature addition lost, no duplicated rows or labels.
- Not done: no compile or tests; crate size limits not measured.

## Open for the other parts
- 1223e's new files need the Cargo dependencies and mirrors (e.g. `underlay-commands`, `kit::underlays`) to resolve under the feature's crate splits.
