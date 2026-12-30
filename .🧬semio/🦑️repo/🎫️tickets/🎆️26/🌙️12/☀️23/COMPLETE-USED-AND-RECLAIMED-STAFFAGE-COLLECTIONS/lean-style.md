# Lean Run: Style Modeller (24 December 2026)

One asset, one style, all four scales in 2D and 3D, handcrafted, published. About 25 to 40 tool calls. The budget of the week ends today at 10:00.

1. Read only: `K/styles-brief.md`, `K/style-notes-<style>.md`, the section `## For the style modellers` of `K/reports/<slug>.md`, the rig and dimensions of the asset, the first part of one finished script of your style from the same collection in `K/🧰️<style>/` (its imports, board calls and writing), and the realistic sheets if you need them. Do not read the whole canon.
2. Write one script `K/🧰️<style>/<slug>.py` with literal, hand-chosen numbers for this asset and this style; each scale is drawn for itself, never derived from the realistic geometry, another style or a finer scale. If the script exists, continue it.
3. All four scales before the first render. Then the three tools of `K/styles-brief.md`, corrections in batches.
4. Look at the contact sheet of every scale, one pose and one clip at 1:50, and the most spread-out pose at 1:200. Hollow things are hollow, the contour never drowns the colour, no pen under 0.1 mm on paper where the notes give a floor, parts that move alone keep their own figure at every scale.
5. `publish.ts <slug>` registers the style; both checks then report no problem for it. Append your section to `K/reports/styles-<style>.md` with a single write. Delete your previews except the four final contact sheets, kept as `K/🗑️generated/accept/<style>/<slug>.<scale>.png`.

Tool calls may wait for a slot: use a timeout of 600000 ms. Exit 241, 137 or 143 is a kill for memory: repeat. No background jobs, no subagents, no polling; other modellers work beside you, touch only your own files. Never edit the realistic file; report a real defect in it in your final message.
Final message, at most four lines: published or not, worst silhouette deviation, what is open.

## Paths, so that nobody searches

Never run `find`, `grep -r` or `rg` over the repo, the home folder or `/`: it blocks the Mac for everybody and is stopped after a minute. Everything lies here: published asset `S/🗂️catalog/<folder>/<slug>/🔣️.json` (folder in `K/assign.json`), renditions `…/<slug>/🎭️styles/<style>/🔣️.json`, scripts `K/assets/<slug>/` and `K/🧰️<style>/`, reports `K/reports/`, sheets `T/🗑️generated/r3-sheet/file/` and `T/🗑️generated/r3-2d/file/`, previews in the folder you pass as `--out`. The tools T, T2, S are defined in `K/brief.md` and `K/styles-brief.md`.

Temporary scripts and pictures go only to `K/🗑️generated/tmp/<style or author>-<slug>/`, never to the shared scratchpad under a generic name: other modellers overwrite them.
