# 📋️ Rules for schema work on the private copy (2026-12-23)

- Design (approved, binding): `schema-design-1223.md` with its "Review" section; fixtures `schema-fixtures-1223/`. Crate splits already done: `batch0-1223.md`. `T` = this folder.
- Work ONLY in `~/.frz/features1223` (clone of the BIM plugin, same relative paths as `/Users/ueli/Documents/semio`). Never edit the live tree's `✏️s` or `🧰️framework`, never `~/.frz/features1223-base` (pristine merge base), never other `~/.frz` folders.
- Framework files are not in the copy: nothing compiles there. Read the real framework sources in the live tree (read-only) for signatures.
- No git command that changes anything. No compiles. Search narrowly; memory is short.
- Follow `CLAUDE.md`: schema first, no comments inside definitions, docstrings start with an emoji, English and German texts, no stubs, concise code, paths under 256 characters in the live repo.
- Each crate at most 262,144 bytes, 32 files, 4000 lines. Measure with a copy of `/private/tmp/claude-501/s/998765731309/scratchpad/m.mjs` pointed at the copy.
- Another agent edits the copy at the same time: stay inside your own files; for a shared file use small targeted edits.
- Report what exists, what is missing and where you deviated from the design, in your own `schema-impl-1223-<part>.md`. Do not claim completeness you have not checked. Reply in under 10 lines.
