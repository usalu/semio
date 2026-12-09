# Mass Deletion Recovery

## Timeline (2026-12-08, local time)
- About 08:10: about 74.8k tracked files vanished (about 71k under `✏️s/🔌️plugins/*`, about 1.6k under `♻️mit-bestand`). Directory shells and `node_modules` stayed.
- 08:30: the replica supervisor (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛞️supervisor/🟦️.ts --boot-child run`, pid 11641) started. It is the only plausible restorer. It was not directly observed writing files, and no restore or prune note was found.
- `git ls-files -d` count: 54838 (08:34), 48807 (08:36), 43216 (08:37), 34711 (08:41), 24524 (08:44), 13408 (08:51), 9054 (08:57), 5296 (09:00), 977 (09:05), 821 (09:07), 813 (09:09). After that it fell only about 4 per minute.
- 09:12: classification run, then restore step (a) below.
- 09:14 to 09:25: the count fell from 136 to 6. Those files are outside `✏️s` and `♻️mit-bestand` (framework, ticket files, `--print`, `-vV`) and are not handled here. About 11 `✏️s/🔌️plugins/📕️norm/…` files (vdi3805, iso16757, en1993) went missing again around 09:14. That is a live norm edit by someone else, not part of the original loss.

## Classification (HEAD vs live vs cut `C=/Users/ueli/.l/3f08/c/6eded833ff20`, under `✏️s` and `♻️mit-bestand`)
| class | count |
| --- | --- |
| same (live == HEAD == cut) | 123605 |
| live missing, cut == HEAD | 895 |
| live missing, cut != HEAD | 6 |
| lost session edit (live == HEAD, cut != HEAD) | 0 |
| live != HEAD, newer edit, keep (1189 of them already equal the cut) | 2413 |
| live != HEAD, live != cut, cut != HEAD (never overwritten; mostly `Cargo.lock` and norm/layout `🦀️.rs`) | 153 |

PDF tree (`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf`): 3495 of 3495 HEAD files were live. Nothing in it was missing or lost. The live tree now has 3496 files.

The two named session-edited files (`🪟️windows/🦀️.rs` and `🖼️page/🧪️tests/🔬️unit/🦀️.rs`) are live with the cut content. `windows/🦀️.rs` contains `prepare_scene_pages`.

## Restored
Script: `recovery/restore.py`, which uses `open(...,'xb')` so it never overwrites. Classifier: `recovery/classify.py`.
- 893 files that were still missing were written from `git cat-file blob` (HEAD).
- 4 files that were still missing and where the cut differs from HEAD were written from the cut. They are the norm `✅️checks` and `🌲️outliner` windows under `en1992` and `en1993`. Two more files with a cut/HEAD difference (en1997) had already been restored by the supervisor in between.
- 0 lost edits needed rewriting.
- Never touched: the 153 files where live differs from both HEAD and the cut.

## Test
`repo capacity run --memory=3072 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-stdio-pdf-page-editor-tests -j 2`
Log: `🗑️generated/page-editor-tests.log`
Result: NOT VERIFIED. The run was admitted by the capacity gate, went through graph read and "tasks: 1 stale, 0 up to date", then exited with code 2 after about 15 minutes. No compiler error and no `test result` line was printed. The 85/85 target was not confirmed. The cause is probably the tree still being rewritten by the supervisor and live edits (owner custody validation ran at the end). Re-run when the tree is quiet.
