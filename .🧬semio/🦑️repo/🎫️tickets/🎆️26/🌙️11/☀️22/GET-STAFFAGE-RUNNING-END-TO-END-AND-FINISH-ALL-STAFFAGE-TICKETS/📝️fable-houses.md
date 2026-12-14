# 📝️ Lane fable-houses: Silhouette Rows of Six Houses (2026-12-13)

## Result

All six houses pass the catalog silhouette gates at every authored scale (1:500, 1:200, 1:100, 1:50; side elevation, front, plan; default pose `self-weight`): 24 of 24 rows PASS with `measure.ts` on the live catalog, 0 MISS. Full proof `VALID … schema 0, validateAsset 0, checkVolumes 0` and check CLI `✓ <slug> (1/1)` (realistic file plus its five renditions) for each house. Candidate, landing copy and live catalog file are byte-equal.

| House | Live file sha256 (12) | Worst row before (m / limit m) | Worst row after (m / limit m) |
|---|---|---|---|
| corner-football-house | `72117c3dfb7b` | 1.6125 / 0.15 (1:500 elevation) | 0.0187 / 0.03 (1:100), 0.0094 / 0.015 (1:50 elevation) |
| twin-cantilever-house | `1bacf8990dbf` | 0.2062 / 0.15 (1:500 front) | 0.0318 / 0.06 (1:200 front) |
| garden-veranda-house | `686d0ac65fef` | 0.0817 / 0.015 (1:50 elevation) | 0.0019 / 0.015 |
| courtyard-pool-house | `219f7eaef8b3` | 0.0338 / 0.015 (1:50 elevation) | 0.0019 / 0.015 |
| hillside-badminton-house | `6e59c4b0f03b` | 0.0292 / 0.015 (1:50 front) | 0.0019 / 0.015 |
| street-court-house | `e5df2bf3c954` | 0.0239 / 0.015 (1:50 elevation) | 0.0019 / 0.015; 1:500 0.075 / 0.15 |

Lowest IoU: corner-football-house 1:500 elevation 0.987 (gate 0.92); every other row 0.995 to 1.000.

## What happened

- The rows in `W/📝️silhouette-failing-rows.md` had already been fixed and published on 2026-12-13 between 00:29 and 01:32 (`H/reports/house-silhouettes.md`). At 10:45 to 10:48 the replica daemon of this Mac put the files of 2026-12-11 back over them: author scripts, candidates and published files of all eight houses. My first measurement (17:35) showed exactly the old failing rows again.
- The overwritten bytes were kept in `.cache/f/lost/<hlc>/…`. I recovered the six fixed author scripts (and `areas.json` of hillside-badminton-house) from there. Each regenerates its document byte-equal to the file published on 2026-12-13 (sha256 above), so nothing was edited by hand and no script logic had to be redone.
- While the daemon still set edits back (measured: a write to `H/assets/hillside-badminton-house/areas.json` was reverted after 35 to 80 s, three times, also with an atomic rename; second writes to my own new ticket files were reverted too) I kept the recovered scripts as new files in the lane folder and proved on a staged catalog copy. After the coordinator's notice that the daemon is fixed, I landed live: live file equal to the before copy for all six, then one chain per house under one capacity grant.

## Decision per row (drawing or volume)

Read from the difference between the old and the fixed author scripts. I read the differences of twin-cantilever, garden-veranda and street-court line by line; for corner-football, courtyard-pool and hillside-badminton the row is a summary of the saved shape diff and of the changed regions of the script, not a line-by-line reading.

| House | Rows | Wrong side | Fix in the author script |
|---|---|---|---|
| corner-football-house | elevation at all scales (0.38 to 1.61 m), front 1:50 | drawing | elevation and section shapes of the roof cage, swing and window rows regenerated from the solids; one solid changed, eight hidden shapes removed (`H/🗑️generated/fable-limit/logs/diff-corner-football.txt`) |
| twin-cantilever-house | front at all scales (0.20 m) | both | drawing: veranda deck strip and tongue were drawn as one slab in the front view, now board ends (`seen`), and the member section of thin boxes had width and height swapped; volume: the orange pipe loft got an untwisted rotation per station (`untwisted`), so the tube no longer wrings to a waist |
| garden-veranda-house | elevation and front 1:200 to 1:50 (0.076 to 0.082 m) | both | volume: yellow pipe loft with untwisted rotations; drawing: pipe outline gets rounded ends where the end face turns to the viewer (`thick` with bulges) |
| courtyard-pool-house | elevation 1:100, 1:50 (0.034 m) | drawing | railing and glass pane strokes drawn at the true member width (167 changed lines, mostly `pane-strokes`/railing drawing code) |
| hillside-badminton-house | elevation and front 1:50 (0.021, 0.029 m) | drawing | pipe cage and fine members drawn from the solids at true width (327 changed lines) |
| street-court-house | elevation 1:50 (0.024 m) | drawing | the arched pipe seen from the side now ends in the round of the pipe (`Arch.proj`), thin members get the pen of their true width |

garden-veranda-house also carries, as in the published file of 2026-12-13, the anchor `pipe-prop` on bone `cantilever` (local x 5.15), the state the propped-cantilever solver report describes.

## Renditions

Check CLI on the live asset validates the five renditions of each house: `✓` for all six, no `style-envelope` issue. courtyard-pool-house was checked with the five rendition files landed by lane sonnet-renditions (rebinding `loggia-slider` to `house`). Manifest `styles` rows of all eight houses are unchanged after `publish.ts` (`realistic, goofy, aquarell, manga, futuristic, retro`).

## Evidence

Chain: `repo capacity run --memory=1500 --language=en -- sh T/🧰️fable-houses/land-chain.sh` (exit 0). Per house: restore and regenerate (byte-equal to the landing copy), `r3-validate.ts --file … --volumes`, `measure-asset-file.ts` on the candidate, `publish.ts <slug>`, check CLI `--asset <slug>`, `🧰️components-iou/measure.ts <slug>` on the catalog, `cmp` candidate against live.

| House | Proof | Check | measure.ts on the catalog (elevation / front / plan distance in m at 1:500, 1:200, 1:100, 1:50) |
|---|---|---|---|
| twin-cantilever-house | VALID 0/0/0 | ✓ | 0.0750/0.0750/0 · 0.0270/0.0318/0 · 0.0075/0.0075/0 · 0.0019/0.0019/0 |
| garden-veranda-house | VALID 0/0/0 | ✓ | 0.0187/0.0187/0 · 0.0075/0.0075/0 · 0.0037/0.0037/0 · 0.0019/0.0019/0 |
| street-court-house | VALID 0/0/0 | ✓ | 0.0750/0.0750/0 · 0.0225/0.0075/0 · 0.0112/0.0075/0 · 0.0019/0.0019/0 |
| courtyard-pool-house | VALID 0/0/0 | ✓ | 0/0.0187/0 · 0/0/0 · 0.0037/0.0037/0 · 0.0019/0.0019/0 |
| hillside-badminton-house | VALID 0/0/0 | ✓ | 0/0/0 · 0.0075/0.0075/0 · 0.0037/0.0037/0 · 0.0019/0.0019/0 |
| corner-football-house | VALID 0/0/0 | ✓ | 0.0530/0.0419/0.0187 · 0.0270/0.0075/0.0075 · 0.0187/0.0187/0.0037 · 0.0094/0.0019/0.0019 |

Limits: 0.15, 0.06, 0.03, 0.015 m. The same 24 rows passed before landing on the candidates (`measure-asset-file.ts`, exit 0).

Looked at: three-view sheets (light-line, before and after) of all six houses at the four scales were rendered with `draw-asset-file.ts` (48 PNG); opened corner-football 1:500 before and after, twin-cantilever 1:100 before and after, garden-veranda 1:50 after, hillside-badminton 1:200 after. The views are coherent; the differences are at member scale (pipe ends, board ends, last window column), as the measured distances say. The other 42 sheets were rendered but not opened. The logs and PNG were deleted with the generated folder.

## Files

Lane folder `T/🧰️fable-houses/`:
- `<slug>/author-<slug>.py` for the six houses and `hillside-badminton-house/areas.json`: the recovered sources.
- `landing/🏠️houses/<slug>/🔣️.json`, `before/🏠️houses/<slug>/🔣️.json`: final and previous catalog file of each house.
- `land-chain.sh` (restore, prove, publish, check, measure), `measure-asset-file.ts` (the gates of `measure.ts` for a file), `draw-asset-file.ts` (three views of a file to PNG).

Changed outside the lane folder:
- `H/assets/<slug>/author-<slug>.py` and `H/assets/<slug>/🔣️.json` for the six houses, `H/assets/hillside-badminton-house/areas.json`.
- `S/🗂️catalog/🏠️houses/<slug>/🔣️.json` for the six houses.
- `S/🗂️catalog/🔣️.json`: the six rows rewritten by `publish.ts` with identical content.

## Left open

- slope-cantilever-house and stacked-box-house were set back by the same event of 10:45 (not in this lane): their newer author scripts and documents are in `.cache/f/lost/` (`1796989241005…`, `1796989241009…` `model.py`, `1796989241016…`, `1796989241017…`, `1796989241037…`, catalog copies under `1796958996568-000230/-000231`). That folder is pruned by age.
- The catalog-silhouette suite itself (`S/🧪️tests/🧊️catalog-silhouette`, `every-pose`) was not run here; only its gates through `measure.ts` in the default pose.
- The section "Replica set-back" of the brief was not readable (the brief on disk had its old content); I followed the coordinator's two messages.
