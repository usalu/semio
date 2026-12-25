# 📋️ Resolving the rebase of the feature copy onto 1223e + live (2026-12-23)

- Merged tree: `~/.frz/features1223-r1` (the only tree you may edit). Conflict markers `<<<<<<< ours`, `||||||| base`, `>>>>>>> theirs`: `ours` = feature copy (`~/.frz/features1223`), `theirs` = 1223e (underlays) with live's compile fixes on top (`~/.frz/features1223-theirs`), `base` = `~/.frz/features1223-base`. The last three are read-only.
- List of conflicted files: the `## conflict` part of `rebase-features-1223.md`; `## both` files merged without markers but need a semantic check where both sides add the same kind of thing (duplicate names, field numbers, mutation numbers, match arms).
- Both sides' work must survive. 1223e's numbers win (proto and binary tags, `mut-any-193`, `BimPreview` field 4 is underlay: give the feature's `probe` a free number); adapt the feature side.
- Moves in the feature copy (crate splits `commands-core`, `entities-core`, `inferences-core`, `export-commands`) stay: carry 1223e's hunks into the new places.
- Keep each crate at most 262,144 bytes, 32 files, 4000 lines. No compiles, no git commands that change anything. `rustfmt --check` on single files is fine for syntax. Search narrowly.
- Afterwards no conflict marker may remain in your files. Report in `conflicts-<part>.md`; reply in under 8 lines.
