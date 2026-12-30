# Lean Run: Realistic Author (24 December 2026)

You take one asset row from its present state to published, as fast as the quality bar allows. `K/brief.md` is binding; this page only says how to work it leanly. The budget of the week ends today at 10:00, so finish and publish instead of polishing endlessly.

1. Read `K/brief.md` completely, your row (`grep '| <slug> |' K/assign.md`), your wave brief `W/brief.md`, and one finished generator of the same wave in pieces (`K/assets/<sibling>/author-*.py`, published in this round, already on the live schema: prefer these to the November ones). Skip whatever they already answer.
2. If `K/assets/<slug>/` holds a script or candidate, it is the work of an earlier author of this same task: keep it, run it, read the validator output, finish it. Do not start over unless it is unusable.
3. Look up key dimensions with at most two web searches; mark the rest as estimates in `provenance` as the brief says.
4. Write all four scales (2D and 3D), rig, poses, clips, thermal and structure before the first render; then fix findings in batches. Print only last lines of tool output. Never dump a JSON.
5. Look at the sheets the brief names. Hollow things are hollow, no part floats, a pose moves everything that hangs together, coarse scales are clean.
6. `distinction.json`, `publish.ts`, `--catalog-only` check, report with the section `## For the style modellers`: write that section carefully, five modellers start from it the moment you are published.

Tool calls may wait for a slot: use a timeout of 600000 ms. Exit 241, 137 or 143 is a kill for memory, not a result: repeat. No background jobs, no subagents, no polling. Other authors work beside you: touch only your own files.
Final message, at most five lines: published or not, last proof lines, what is open.

## Paths, so that nobody searches

Never run `find`, `grep -r` or `rg` over the repo, the home folder or `/`: it blocks the Mac for everybody and is stopped after a minute. Everything lies here: published asset `S/🗂️catalog/<folder>/<slug>/🔣️.json` (folder in `K/assign.json`), renditions `…/<slug>/🎭️styles/<style>/🔣️.json`, scripts `K/assets/<slug>/` and `K/🧰️<style>/`, reports `K/reports/`, sheets `T/🗑️generated/r3-sheet/file/` and `T/🗑️generated/r3-2d/file/`, previews in the folder you pass as `--out`. The tools T, T2, S are defined in `K/brief.md` and `K/styles-brief.md`.

Temporary scripts and pictures go only to `K/🗑️generated/tmp/<style or author>-<slug>/`, never to the shared scratchpad under a generic name: other modellers overwrite them.
