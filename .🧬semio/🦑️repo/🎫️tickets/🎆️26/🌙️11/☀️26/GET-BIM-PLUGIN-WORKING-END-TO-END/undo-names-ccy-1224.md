# Undo/history row names (BIM)

Working copy: `~/.frz/ccy-undo`. Nothing was compiled or run.

## Change
- Framework hook `history_edit_label(snapshot, command, forwards, inverse) -> Option<LocalizedLabel>`, default `None`: `ArtifactApp`, `ArtifactEditor`, `EditorApp` forwarding; used in `history_row` (`🧵️instance/👷️jobs/📥️staging/📨️dispatch/🦀️.rs`) after the tool-run label. `None` leaves the previous naming.
- BIM builds every name in `✏️any/✏️editor/🏷️history-names/🦀️.rs` (EN, DE): verb + kind + authored name; unnamed: verb + kind; several: verb + count + kind; deleted rows are read from the edit's inverse.
- Mixed operations: the command label. Creations accompanying a creation (storey plus its plan view): named by the first.
- `naming::found` is now public.
- Laws: `✏️editor/🧪️tests/🔬️unit` (`a_history_row_is_named_...`, cases in `🪧️history-names.json`): single, several, deleted, unnamed.
- Default law: `an_app_without_its_own_row_name_keeps_the_leaf_label` in the framework `📔️command-log-laws`.

## Open
- No third-party oracle: the names are wording, not computation.
- The history edit panel (time-travel ledger) and composed members' rows still use leaf labels, which carry ids.
- An already projected row is not renamed when its element is renamed, until the history view is rebuilt.
- Grid lines and other rows outside `naming`'s collections show the kind only unless the edit's own payload states a name.

## Second reading
- Unnamed elements read by number ("Wall 3" / "Wand 3 verschieben"); names without digits are quoted („South“).
- Views: `view-plan` etc. map to the noun "view"; before, view names were dropped. Deleted named openings read as door/window, not "opening".
- Sub-rows use the same hook (`history_mutation_views` / `history_undone_mutation_views` now take the snapshot and inverse).
- Payloads are serialised only when an id is missing from the model.
- Parse-checked with rustfmt only; laws and expected strings (e.g. "Create storey 3") not run.
