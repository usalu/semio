# Compare our norm files with the fleet's versions

This machine has published nothing since 20 December 09:31. Before it publishes again, each norm decides for its own files which side is right. Reading and editing only; no cargo run, no typecheck, nothing that asks for more than 512 MB.

1. Your files: `grep -P '^<norm>\t' fleet-compare-real-2026-12-22.tsv` in the ticket folder (columns: norm, class, path, head origin and time, ...; `<norm>` is e.g. `en1993`, `din16798`).
2. For each file compare: ours in the live tree, theirs at `~/semio-rescue/fleet-heads-20261222/<path>`, and git HEAD (`git show HEAD:<path>`; no other git command).
3. Decide per file: `ours` (ours contains or deliberately replaces everything of theirs), `theirs` (theirs is newer and ours adds nothing) or `merge` (both contain something the other lacks).
4. For `theirs` and `merge`, bring the missing content into the live file by hand. Never weaken a correction you made on purpose; schema and Rust model are the authority for twins.
5. Write `fleet-compare-<norm>-2026-12-22.tsv` (path, decision, reason in a few words) into the ticket folder and run your light TypeScript tests again if you changed something.
6. Do not copy whole folders, do not touch modification times, and start nothing that publishes or resolves conflicts.
