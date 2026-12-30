# Child Session Brief

**Pace (dev, 2026-12-23 22:02: do not overpace, finish productive work as early as possible):** one agent at a time per realistic session and two per style session, always on the asset closest to done; an asset is finished and published before the next begins; one fresh, lean agent per asset: it reads the style notes (or for realistic work the brief's differences, the saved script and the validator output), not the whole canon, and long transcripts are not resumed. No polling turns, no status turns. Every session coordinates only (Opus 5.6 medium) and lets subagents do the work.

- Folder: the shared checkout `/Users/ueli/Documents/semio`. No worktree, no branch, no commit, no git command that modifies anything. Do not open, close or reopen tickets or goals: the parent session owns the ticket this file lies in (`K`). Never ask the dev, never wait on a prompt.
- Agents: `subagent_type: general-purpose`, `model: fable`, `effort: medium` for all 2D and 3D modelling; Sonnet medium for medium to high tasks, Haiku medium for read-only audits. If Fable is refused, retry later and report it; never replace it silently.
- Give an agent a short prompt: its asset(s), its style, and the absolute path of its brief (`K/brief.md` or `K/styles-brief.md`), which it must follow completely. Do not repeat the brief.
- Memory: 16 GB for everybody. Tools run only through `K/slot.py`. Before a new batch look at `memory_pressure | tail -1`; below 30 % free, start no more agents until it recovers.
- An agent that dies or stops early: continue it with SendMessage, or start a new one that picks up its files.
- Accept an asset only after your own check: the validators named in the brief pass on the published file, and you have looked at a sheet of it yourself. Send defects back to the author. Validators are the floor, looks are the bar.
- Shared defects go to `K/requests.md` (one section each, single append). Do not edit shared code or tools.

## Realistic sessions

One agent per asset row of your list in `K/assign.md`, brief `K/brief.md`. Done: every row published, catalog-only validation `VALID`, check CLI `✓`. Ledger: `K/reviews/session-<name>.md`.

## Style sessions

You own one style for all 75 rows of `K/assign.json`. Agents of about four assets of one collection each, brief `K/styles-brief.md`. An asset is ready for you when `S/🗂️catalog/<folder>/<slug>/🔣️.json` exists and its report `K/reports/<slug>.md` has the section "For the style modellers". Assets are published continuously by other sessions: start agents for what is ready, use a waiting loop (sleep up to 10 minutes per call) for the rest, and go on until all 75 have your style. Until the first are ready, have one Fable agent study the canon and write `K/style-notes-<style>.md`: one page with the palette by material (old timber, rusty steel, zinc, glass, stone, ceramic, brass, sheet metal, plastics), how the style draws traces of use, and the library calls to use; every later agent reads it.
When a realistic file changes after you styled it, re-check its rendition. Done: 75 renditions with all four scales in 2D and 3D, `check-styles-all.ts` and `check-volumes.ts` clean for your style, one contact sheet per asset looked at by you, manifest rows list the style. Ledger: `K/reviews/session-<style>.md`.

Final report of a session: at most ten lines, counts and what is open.
