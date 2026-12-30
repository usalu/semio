# Handoff: Complete the Used and Reclaimed Staffage

Written 24 December 2026. This file is enough to continue in a new chat. `K` = this folder, `S` = `🎓️teaching/🏛️architecture/🧍️staffage`.


## What the dev asked for

- Complete the staffage with more used/reclaimed assets; every style and every level of detail handcrafted.
- Fable 5.2 medium for all 2D and 3D modelling, the main chat on Opus 5.6 medium for coordination, Sonnet 5.6 medium for medium to complex tasks, Haiku 5.5 medium for read-only work.
- Act autonomously, fix fundamental issues found on the way, treat it end to end. Later messages: do not overpace, finish whole assets early, do not interrupt running work.

## State (24 December 2026, 23:30; replaces everything below that contradicts it)

- **Complete:** 75 of 75 assets published, each in six styles and four scales in 2D and 3D (1800 of 1800 cells, `python3 K/status.py`), catalogue 465 assets. Every asset was reviewed by a second agent, findings corrected.
- **Suites on the final state:** 19 of 19 quick, 84 of 84 long (`./run-integration.sh`, about 90 minutes): every pose of 112 assets, the model audit of all 75, three views of all 465. All other staffage cases (182) ran too: 171 passed at once, 11 were repaired (stale file copies, outdated expectations, the playground below) and pass; all 54 React cases pass.
- **Playground restored:** a stale copy of 16 December had overwritten the newer component (footprint placement, room below the ground line, header actions). It came back from the store of overwritten files; no other file of the modules or the React target was found reverted.
- **Sweeps no suite covers** (`integration.md`, "Second round"): drawing against body in every pose 75 of 75 without a miss; nothing below the ground by more than 5 mm in any pose or clip.
- **Release:** built with `repo run @teaching/staffage-site:build --configuration=release` (output `.cache/b/p/m/vite/release/<hash>/out`), checked with `release/check-release-artifact.mjs <out> --require-current` of the houses ticket, synced into `~/Documents/staffage.semio-tech.com`. Commit and push are the dev's. 846 MB of the 1 GB GitHub Pages allows.
- Modelled with Fable 5.2 medium; from 06:45 to 10:00 with Opus 5.6 high, while the Fable limit was used up.
- **Engine corrections:** new polygon union (`reports/polygon-union.md`: 1.3 million inputs within 0.1 micrometre of shapely; the former one had spikes up to 242 mm and could not draw five states), chilled-water circuits, open strokes on turned bones, closed cavities judged over all poses, thickness rule with a tolerance of 10 micrometres; the styled preview draws with sharp instead of Chrome.
- `slot.py` is a first-come queue with three lanes. More slots than now make the 16 GB Mac thrash; `slots.py` shows the throughput.

## Decisions of the dev

1. **Replica:** synchronization is off on this Mac (g1-m03), so all of this exists only here. A stale put of g1-m21 is held (`repo replica status`). Before switching sync on: `python3 K/guard.py check`, publish with base, check again afterwards. Safety copy: `~/Library/Caches/semio-staffage-safety/`.
2. (Kept as it is until the dev says otherwise.) Futuristic pens under 0.1 mm at the coarse scales: raise them for the whole catalogue or keep them.
3. The two old safety copies of 13 December (7 GB) in the same folder: keep or delete.

## State of the night before

- 75 assets planned (`assign.md`, `assign.json`): 53 rows never started in November, 22 HVAC rows specified on 23 December.
- 29 published in the realistic style, 28 complete in all six styles and four scales. Always measure: `python3 K/status.py [--open]`.
- `used-music-stands-and-chairs`: aquarell missing (nothing drawn), manga missing (draft saved), goofy published with a defect (moving parts missing in the playing pose at coarse scales).
- 46 assets not published; 14 of them have a saved author script or candidate in `K/assets/<slug>/`.
- Fable's weekly limit is used up; reset on 30 December at 22:00. Measured cost: about 0.4 % per rendition with one fresh agent per asset, about 0.5 to 0.7 % per realistic asset; the open work needs about 115 % of one week.

## Files

| File | Use |
|---|---|
| `todo.md` | order of work after the reset, polish list, closing tasks |
| `brief.md`, `styles-brief.md`, `session-brief.md` | binding briefs for authors, style modellers and child sessions |
| `style-notes-<style>.md` | one page per style, read instead of the whole canon |
| `queue.md`, `reviews/session-*.md` | order and ledgers, with the steps to resume |
| `publish.ts`, `review.sh`, `slot.py`, `guard.py`, `status.py` | publish, review board, memory limiter, reversion check, matrix |
| `integration.md` | how to bring new assets into tests and documents, with the results so far |
| `reports/` | one report per asset, `regression-repair.md`, `styled-solids-fix.md`, `turned-paint-order.md` |
| `requests.md` | shared defects and answers |

## Child sessions (paused, wait for a message)

They keep their context and can be continued by SendMessage from a new chat, or replaced by new ones that read the ledgers.

| Name | Session |
|---|---|
| instruments | `local_87f7a42c-a3b2-4b65-98c4-a2b26a23f3eb` |
| hvac | `local_07b7377e-523b-4253-953e-b8203c858d25` |
| style-goofy | `local_28c30b7d-aa8e-456c-9010-31c37071b602` |
| style-aquarell | `local_375f9f86-e3a4-4ab3-aca7-24280fb74775` |
| style-manga | `local_e9ad75d2-0d16-4d3b-95ea-39107e98cf59` |
| style-futuristic | `local_3a6a9207-5497-41fe-925c-82f5b89d5894` |
| style-retro | `local_b261fa80-855b-4c79-8426-ecee610cb17f` |

The agent ids in `queue.md` belong to the closed chat: start a fresh agent per asset that picks up `K/assets/<slug>/`.

## Things to know

- Replica: older file versions were published over newer ones on 16 December. 58 files are restored on this Mac only (`reports/regression-repair.md`). Publish them with their base before this Mac syncs again; run `guard.py check` often and `guard.py record` after accepted work.
- Do not trust validators alone: look at every board, also poses at coarse scales. Hollow things are hollow, no material `colour` in realistic assets, no claimed sources that were not opened.
- Exit 241 is a kill for memory, not a result.
- Disk: about 7 GB free. `~/Library/Caches/semio-staffage-safety` (7 GB, two copies of 13 December) looks like a backup: only the dev decides.
- Open decision of the dev: raise the futuristic pens under 0.1 mm for the whole catalogue or keep them.

## Engine work of this round

- 2D paint order of turned objects fixed (`S/🔨️modules/🎨️depiction/🧊️depth`, `reports/turned-paint-order.md`). Wrong area in plan: bathtub 22.9 to 0.3 %, carried ironing board 64.2 to 0.2 %, carried french horn 21.3 to 1.4 %. No order change in default poses and unturned views of 419 assets (`volleyball-player` only sampled).
  Open: the front of the turned bathtub in futuristic 1:50 got worse (1.6 to 21.8 %, the 2D solid hints of that rendition are shorter than its body: fix the rendition); small patches can flicker while a clip turns an object; a turned view takes up to 140 ms instead of under 10 ms; `plan-projection` and the repo typecheck did not run to a verdict; three `person-pushing-bicycle` views already failed to draw before.
- Preview tool of the styles ticket fixed: it hid styled solids and crashed on `body` shapes (`reports/styled-solids-fix.md`).

## Start in the new chat

> Continue the staffage ticket 26/12/23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS. Read its handoff.md, then todo.md, and go on.
