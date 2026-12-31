# Mesh 42 and unsent work (g1-m03, g1-m06), 2026-12-30

**Yes, in two places: 42's `read` verb can send files up to 64 MiB to a peer (41 stops at 1 MiB), and in a disk emergency 42 can get as far as deleting `.cache/f/lost` copies where 41 would have freed enough earlier and stopped.** Otherwise I found no new way to delete, overwrite, move or hide unsent work, or to restart the sync, but several old ways hit unsent work in 41 and 42 alike.

Read only; nothing was run. "Read" means seen in the text, "inferred" means concluded from it. Line numbers: `42:` and `41:` are the mesh `🟨️.mjs` (stage `~/.local/share/semio/mesh-42-stage/tree/`, live checkout). `E` = `🚨️emergency/🟨️.mjs`, `R` = `🚨️emergency/🧽️reclaim/🟨️.mjs`, `L` = `🧺️lost/🟨️.mjs`, `B` = `🧹️build-outputs/🟨️.mjs`, `H` = `../🚑️healer/🟨️.mjs`, `S` = `../🟦️.ts` (sidecar supervisor).

Who starts `collect` (read): only a `collect` call. A peer's healer sends it when this machine reports less than 24 GiB free (H 42:128); also the CLI (42:2158), the gate verb (42:2090) and the storage window's clear. A helper round does not collect on its own machine (H 42:323 skips itself). The steps run in order and stop once free space reaches 32 GiB (42:1957).

| Pt | Place (42 / 41) | What it does | Root | When | 41 against 42 | Can it hit unsent work |
|---|---|---|---|---|---|---|
| 1,7 | R 42:159-180 / 41:166-187 | Deletes old `lost` copies (> 2 days, unheld, sha256 found as a `put` in a journal of the local store, R 41:113) and `runs` entries (> 1 day) | `.cache/f/lost`, `.cache/f/runs` | `collect`, free < 24 GiB | Same rule. **42 reaches it more often** (row "limits") | **Yes, both.** `lost`: the proof also reads this machine's own journal, so "published" need not mean another machine has it (inferred) |
| 1,7 | 42:1323, 1960-1969 / 41:1215, 1577-1584 | Deletes entries older than 1 day in `runs`, `task-logs`, `tmp`; no holder check | `.cache/f` | `collect`, free < 32 GiB | Same; 42 also records it | **Possible, both**, if something unsent is left there (I saw no such use; `tmp` is empty here) |
| 1,7 | 42:1349-1360, 1955 / 41:1241-1251, 1572 | Deletes `held-stale.evidence.jsonl` 7 days after a marker naming its sha256 | `.cache/f` | every full `collect`, any free space | Same | **Yes, both** (evidence of held changes); only with the marker |
| 1,7 | 42:825 -> L 42:66-89 / 41:810 -> L 66-89 | `sweep-lost` moves named files to `.cache/f/lost`; tracked files never move, untracked ones do; size/time check only if the caller sends them (L:84) | checkout -> `.cache/f/lost` | remote or CLI call; I found no automatic sender | Same (only `git` gets `core.fsmonitor=false`) | **Yes, both**: a new, not yet tracked file |
| 1,7 | B 42:125; B:34-36, 167 | Deletes `dist`, `cargo-artifacts-*`, `pkg`, `.lake/build`, images, and files > 64 MiB that are logs or lie under a ticket `🗑️generated`; only git-ignored (or ticket output) and untracked | checkout, ticket folders | `collect`, free < 28 GiB; age 12 h, down to 30 or 10 min | Same | **Yes, both**: ignored files are never sent, so these are the only copy. Unsent edits of tracked files: no. New non-ignored files: no |
| 1,7 | E 42:205, 221-226 / 41:235, 251-254 | Renames a cache partition aside and empties it; empties `.r/u` | `.cache/b/p`, `b/n`, `b/o`, `b/r`, `.r/u` | `collect`, free < 24 GiB, unheld, unleased | 42 takes less: `p` only with `p/image.json`, `r` only with `fixed.dmg`, never ends a process (41: E 215-217) | **Yes, both**, for what only exists there: cache server index in `b/p`, `b/o`. `b/s`, `b/c`: not taken |
| 1,7 | 42:1796-1801 / 41:1480 | Judges set-aside folders (`birth-`, `torn-`, `-stranded-`) | `.cache/b` | `collect`, free < 28 GiB | 41 deletes all idle 1 h. 42 waits 24 h; keeps index, measurements, `s`/`o`/`c`, unknown names | 42 less than 41. One skip of the wait: a folder 42's own emergency marked `.condemned` |
| 1,7 | 42:1877, 1922 / 41:1515, 1541 | Deletes broken or leftover image folders | `.cache/b/<name>` | every `collect` | 42 takes a subset: content without anchor, links, held or leased are kept | 41 yes (could delete content in `m`/`v`); 42 no more than 41 |
| 1,7 | 41:1459 / 42:1650-1670 | 41 deletes cache folders the ledger does not name; 42 only names them | `.cache/*` | free < 28 GiB | Removed in 42 | 41 yes; 42 no |
| 1,7 | 42:1589 / 41:1402 | Empties an over-budget file of a ledger area | `.cache/<area>`; `b` and `f` excluded | free < 28 GiB | 42 keeps held or leased files | No for `.cache/f`. 42 less than 41 |
| 1 | R 42:196-215 / 41:203-222 | Deletes idle build sessions and unit lanes | `.cache/b/r/m`, `.cache/t/r/s`, `.cache/u/l` | free < 24 GiB | Same | No (rebuildable) |
| 1 | R 42:234 / 41:241 | Retires the old overlay volume and its images | `~/.lv` (outside) | every `collect`, if unheld and no land live | Same | Possible, both, if old overlay work was never landed (inferred) |
| 1 | 42:1971, 2023 / 41:1586, 1638 | Old code seals; cache files older than 7 days | entry folder, `.cache/f/code`, launcher cache | `collect` | Same | No |
| 1 | 42:1527 / 41:1360 | Retires build images | `.cache/b/*/fixed.dmg`, placed images | free < 28 GiB | Same, plus a record | No (rebuildable) |
| 1 | 41:1218 / 42:1326 | 41 deletes `~/.l/*.checkout` (7 days, or 30 min under pressure); 42 only counts | outside | `collect` | Removed in 42 | 42 no |
| 1 | R 41:60 / 42:55 | 41 thins Time Machine snapshots; 42 only names them | outside | free < 24 GiB | Removed in 42 | 42 no |
| 1 | 42:242, 262 | Retired keys, temp files, mesh folder | mesh folder, store (outside) | provisioning | Same | No |
| 2 | 42:738, 727, 1022 / 41:723, 712, 914 | Writes or removes the sync-off file and rebaseline marker | `.cache/f` | only by verb | Same | Changes the sync, no work lost by the write itself; same |
| 2 | E 42:222-223 | **New**: writes `.condemned` and `.origin.json` beside a set-aside folder | `.cache/b` | disk emergency | New | No |
| 2 | 42 `removed.jsonl`, `disk.json`, `census.json` | Records | mesh folder (outside) | `collect`, status | New record | No |
| 3 | 42:1131-1180 / 41:1023-1072 | Signals the replica daemon / build agent | - | `restart-replica`, `restart-ready`, rebaseline verbs | Same rules; signals go through `⚔️commands` (only refuses more, under test marks) | Same in both; installing does not call it |
| 3 | E 41:215-217 | 41 ends repository processes below the critical floor (replica was on its never list) | - | emergency | Removed in 42 | 42 no |
| 3 | S 41:303 | A running healer is not restarted when its text changes; the hash is checked only when a slot is claimed (daemon start, or not running) | - | - | Unchanged | No |
| 4 | gate verbs | `rebaseline`, `sync-on`, `sync-off`, `sweep-lost`, `lost`, `adopt` functions and the admission check are textually the same; `restart-replica` differs only in the signal wrapper; verb list unchanged in the schema | - | - | **No change** | - |
| 4,7 | 42:834 -> L 42:124 / 41:819 -> L 99 | **`read`**: 41 whole files up to 1 MiB; 42 also parts of files up to 64 MiB, and sha256 only (2000 paths) | checkout (not `.git`, `.cache`, `node_modules`, `target`) | remote call by a fleet peer | **Wider in 42** | **Yes, new**: a large unsent file can now be sent |
| 4 | `status` | Also answers cache partition anchors, last reinstall output (300 chars), unknown folder paths, removals | - | every status call | Wider | Sends names and text, no work files |
| 5 | schema `Policy` | No limit cleans younger, at more free space or in a new root (`buildViews`, snapshot thinning, undeclared sweep removed; 24 h floor and `backing` added). But because 42 frees less in the earlier steps (no `~/.l`, no thinning, more set-aside folders and unknown folders kept), the stop at 42:1957 comes later, so `lost`/`runs` (R 42:159) and partitions (E) run in cases where 41 had already stopped | `.cache/f/lost`, `.cache/b` | disk emergency | **Later steps reached more often** | **Yes** (logic read; how often it happens inferred) |
| 6 | H 42 (healer text) | Mesh install copies only the gate; the new healer runs only after the healer process restarts. Its change (with the prerequisite `healer-check-before-replace-stage`, `🚪️replace`) removes files only in the mesh folder and adds `installer.json` in the store | outside | after helper restart | New | No |
| install | 42:449-481, 437-445 / 41:434, 421 | `meshProvisionV1`, `meshInstallLocalGateV1`: keys, store row, mesh folder, mesh service (not the replica) | outside | each provisioning round | Install now compares the number of the written text | No |

## Which machine gets 42 by itself (inferred)
- g1-m06 (helper 41): 41:424 compares the installed number with the number in memory (41), so it writes the 42 file at its next round; peers' `collect` and `read` then run 42 at once.
- g1-m03 (helper 40): if its installed gate is already 41 and the 40 text has the same check, 41 > 40 refuses and 42 is **not** installed until the helper restarts. If its installed gate is still 40, it installs 42.

## Not settled
- The landed text of 40 was not identified. Several stages say 40, none is known to be the landed one; a search of the store blobs showed no hit (it may have hit its time limit). Everything compares with 41.
- One base of the 42 stage no longer matches the live file: `🧺️fleet-collect/🧬️schema/🔣️.json` (stage base `e3b1eab1`, live `313fdf8c`). The staged file lacks the live `setup-folder` class and its `.git` protection mark, so landing it as it is would drop a newer change. It needs a re-join.
- The prerequisite `entry-guard-stage` (boot entry) was only skimmed, not audited.
- Whether the replica daemon restarts itself because new code lands in the checkout (independent of the number 42) was not examined.
- Whether anything unsent really lies in `.cache/f/tmp`, `task-logs`, `b/p` or `b/o` on g1-m03 and g1-m06, and their free space, cannot be seen from here.
- Whether the local store (`/Users/Shared/semio-store`) holds the blob of a `lost` copy that R counts as published was not traced.

## Result of the split, 30 December (held stages only; nothing landed, installed or published)

The table above describes 42 before this change. Its `read` row and the `lost` part of rows 1,7 and 5 no longer apply to 42.

| Stage (`~/.local/share/semio/`) | Sum (`stage-sum.py`) | Files | What |
|---|---|---|---|
| `mesh-42-stage` | `861b5376c0a8db22fbf89d61b5102bebf1fe50c0ce8ebea973873f892264f597` | 82 (was 81, `5b359727…`) | `Policy.disk.emergency.lost.removal` is `held`: the emergency clean-up removes nothing below `.cache/f/lost` and says so in one row `lost-held` (`mesh.emergency-lost-held`, EN/DE, count and bytes). Lifting it is the one word `proven`. `runs` unchanged. `read` is live's. |
| `mesh-reads-large-files-stage` (new, `after` `mesh-42-stage`) | `5a83d8a84ff2fa17cd42d541d153b60472013ef1e5a71b3a11e5bd77e2752ea2` | 8 | Parts of files up to 64 MiB and checksums without content, gate version **43** |

- `read`: functions, gate verb answer, its dispatch, `Policy.lost` and the message `lost.read` compared as text with live: equal. `lostPathVerdictV1` and `lostWalkV1` are equal to live including docstrings; `Policy.lost` has live's rows and values, none added or removed. 42 changes neither function.
- Nothing else in 42 used the parts (healer, collect and CLI send no `read`).
- **43 is needed** for the wider reading: the same number would let the sealed copy of the start program and the installed gate overwrite each other, and `gate-text` refuses a changed gate under an old number. So a way back after it needs **44**, not 43.
- **The hold does not cover the replica's own clean-up.** `pruneLostV1` (`🛡️resilience/🟦️.ts`, called by `maintain` in `🔁️replica/🟦️.ts`) still removes proven rounds older than `retentionDays` (14). That is live code, not part of 42.
- With the hold, `lost` only grows, and a disk emergency goes on to the later steps (cache partitions, Rust contents) more often.
- 42 before the split: scratchpad copy `mesh-42-before-split` of the session that did this.
