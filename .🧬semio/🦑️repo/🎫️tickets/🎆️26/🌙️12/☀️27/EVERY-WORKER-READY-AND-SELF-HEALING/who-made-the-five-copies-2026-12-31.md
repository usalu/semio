# 🧬️ Who made `~/.ff`, `.ffab`, `.ffbase`, `.ffm`, `.sv`, and does it still run (31 December, read only)

**Answer.** Claude sessions on the hub made them by hand on 22 December, as private work trees for the landing package "install A" and for the serving fix. No script that creates them was found. Nothing that names them runs now.

| Copy | Folder born | Purpose | Evidence |
| --- | --- | --- | --- |
| `.ff` | 22 Dec 05:12 | install A work and test tree | read: `next-install/item10-rebase/warm-trial-status.md` line 1, `sync.py` |
| `.ffbase` | 22 Dec 09:05 | baseline: copy of `.ff` with every install A path reset to live, for before/after timing | read: `item10-rebase/install-a-status.md` line 69, `run2.py` |
| `.sv` | 22 Dec 14:31 | clone in which the serving fix was built and tested | read: `serving-fix/README.md`; `serving-pauses-2026-12-22.md` line 90 |
| `.ffab` | about 16:20 (folder birth says 05:12, inherited from `.ff` by clonefile: inferred) | second helper's work on packages A, B-min, C | read: `item10-rebase/clone-calls.md` ("one-call clonefile of ~/.ff by a helper" at 16:20), `a-b-status.md` |
| `.ffm` | 22 Dec 18:20 | "the helper's merge of live and ~/.ff" | read: `next-install/a-b/rebase3.py` docstring |

`next-install/` and `serving-fix/` are below `~/.local/share/semio/`.

## Not found

- The copy commands. No Claude transcript of 22 December is left in `~/.claude/projects/-Users-ueli-Documents-semio/` (first records: July, August, then 25 December on). The only Codex rollout touching those days (started 16 December) does not name the copies, nor do `~/.zsh_history`, the two `history.jsonl`, the `-kinan-wip` transcripts. Why the transcripts are gone is not known.
- `~/.ff` itself is not created by any script seen. The session ids of the makers are unknown; the tickets call them the sessions of the "owner of install A" and their helpers (inactive since 22 Dec 20:41, weekly limit).

## Does it run now

- Measured at about 15:16: `lsof` shows no open file below any of the five; no process command names them; no LaunchAgent names them; no mount or disk image; `crontab -l` is empty.
- `next-install/a-b/twins.sh`, `item10-rebase/logs2/*.sh` and `a-b/rebase*.py` use these trees; none of them runs. They create none of the five (`twins.sh` writes into `.ffab`, `rebase3.py` rewrites files in `.ffab`).

## Not checked

Trash and backups for old transcripts; other Macs; scripts below folders named `files`, `blobs`, `old-trees*`.
