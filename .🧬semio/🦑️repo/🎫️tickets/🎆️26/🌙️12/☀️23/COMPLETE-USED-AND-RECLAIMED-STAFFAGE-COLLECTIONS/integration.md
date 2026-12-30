# Integration of newly published staffage assets

First round: 2026-12-24, 29 new assets (catalogue 390 to 419). Repeat for the 46 that follow after 30 December.
`S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `K` = this folder. Run from the repo root unless stated.

```
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
```

## Steps

1. Check what is published: `python3 K/status.py`.
2. Sources statement (text only): `python3 K/add-sources.py` (all published rows of `assign.json`; idempotent; skips used-zither, used-recorder-set, used-music-stands-and-chairs and notes that already say "general knowledge"). It patches `K/assets/<slug>/🔣️.json` and `author-<slug>.py`.
3. Prove a rerun of the author scripts keeps it: `python3 K/slot.py python3 K/rerun-authors.py <slug...>` (restores the candidate bytes afterwards).
4. Republish each patched slug: `python3 K/slot.py $BUN K/publish.ts <slug>`. Append one line to `K/requests.md`: only provenance text changed.
5. From `S`, regenerate. `repo tools exec bun -- <script>` hung for more than 5 minutes on this machine, so the bundled bun was used (`python3 K/slot.py $BUN <script>`):
   - `🧪️tests/🧊️model-catalog/🧮️units/🟦️.ts` (plan)
   - `🧪️tests/🧊️model-catalog/🏭️folders/🟦️.ts` (38 to 40 shard folders)
   - `🧪️tests/🧊️catalog-silhouette/🏭️folders/🟦️.ts` (22 to 24)
   - `🧪️tests/🧊️three-views/🏭️folders/🟦️.ts` (4, unchanged)
   Shard folders are found by glob; no suite list or registry names them.
6. `everyPose` in `S/🧫️fixtures/🧊️catalog-silhouette/🔣️.json`: add every new asset that draws a `body` shape. Added this round: reclaimed-balcony-railing, reclaimed-cast-iron-bathtub, reclaimed-fire-door, used-pergola, used-raised-garden-bed, used-wheelbarrow.
7. Suites: `K/run-integration.sh` (two `repo test-file` calls; verdicts in `K/🗑️generated/integration/summary.txt`, `ALLDONE` at the end). It uses `SEMIO_PYTHON=.venv/bin/python` (the locked oracle environment is not synchronized), `SEMIO_TEST_FILE_OFFLOAD=never` (a remote run dropped `--level=long` and reported the shards as not exercised) and `SEMIO_STAFFAGE_MODEL_ASSETS` (the model shards audit the new assets only). `K/shards-of.ts` prints the shards that hold the new assets.
8. Counts in documents: `S/README.md` states none; it now has an "Adding assets" section with the regeneration commands.

## Harness fault fixed

`python3 K/guard.py check` lists such copies as "resurrected files".

Stale copies of files that commit 773/774 had moved to `🧪️tests/🧰️support` were back in the case folders (commits 774/775). The case contract (`testing/taxonomy`, `testing/contract`) rejected the cases before any test ran. Nothing imported the copies and the support versions are identical or newer. Removed:

- `🔭️multiview-coverage/`: `⚓️landmarks.ts`, `📊️matrix.ts`, `🔎️scan.ts`, `🖨️proofs.ts`, `🗃️cells.ts`, `🪞️derived.ts`, `🧰️.ts`
- `🧊️three-views/🧰️.ts`
- `🧊️catalog-silhouette/`: `🐍️.py`, `🔍️oracles/`

If they come back after a sync or archivist commit, remove them again.

## Second round: the remaining 46 assets (24 December 2026)

Same steps, plus two sweeps over all 75 assets that no validator or suite covers (`sweep-ground.sh`, `sweep-styles.sh`):

- `prove-every-pose.ts <slug>`: the 2D drawing against the 3D body in every pose, not only the default one. 28 of 75 assets had misses (worst: fire door IoU 0.43, box window 0.72), all corrected at the source; final sweep 75 of 75 with 0 misses.
- `ground.ts <slug> [--style <style>]`: parts that pass the ground in a pose or inside a clip (worst: bagpipes 231 mm at 1:500 while they are lifted). Corrected in clip keys and part numbers; the usual cause is a `smooth` hold segment before a lift, which overshoots: hold keys are `linear`. Goal: nothing deeper than 5 mm. Foundations and footings of the charging pillar, the picket fence, the chain fence and the pram barrier belong in the ground. Write `--style <style>` literally; zsh does not split a variable that holds both words, and the tool then measures the realistic model.

Run both for every new asset before it counts as finished; they are candidates for the catalogue suites of the staffage.

`everyPose` got 13 more assets (every new one that draws a `body` shape). Shard folders: model-catalog 44, catalog-silhouette 39, three-views 11.

What the growth from 390 to 465 assets broke in the harness, corrected at the source:

- `catalog-silhouette`: every pose of the `everyPose` assets (112) ran in the one main case and hit its 900 s limit; the shards now carry them (scenario `every-pose`), and every measurement reports its start and time, so the watchdog no longer takes a slow shard for a dead one. The planned cost is 30 s per asset (was 20).
- `three-views`: units without a measured time counted 0.4 s; all units are measured now (`time-views.ts`), so the work is packed into 11 shards of about 5 minutes.
- `run-suites.sh` never offloads: another machine drops `--level=long`.
- `everyPose` must be compared with the live files after any change of a drawing (four assets began to draw `body` shapes during the corrections).

Model audit: 7 assets had solids with coincident edges (`findings.ts`), which the author tools do not see; corrected.

## Results

| Suite | Level | Result |
|---|---|---|
| asset-validation, tag-titles, asset-power, schema-conformance, volume-schema | quick | pass |
| style-scales, representation-copied, volumes-rules, volumes-connected, catalog-physics, model-catalog | quick | pass |
| React catalog-loading, search-filter-sort, catalog-payload, collections-favorites, tag-titles | quick | pass |
| style-schema | quick | pass (second round: every asset has all six styles) |
| multiview-coverage, three-views | quick | pass |
| catalog-silhouette with 39 shards, model-catalog (33 shards that hold the 75 assets), three-views (11 shards) | long | pass, 84 of 84 |

## Failures that existed before (fixed)

- `everyPose` missed 13 older plants that draw a `body` shape; fixed this round (added to the list; per-asset proof with `$BUN K/prove-every-pose.ts <slug>`, results in "Every-pose proof").

## Quick-level failures: stale copies and the playground (24 December 2026)

**Stale copies.** Six more files that commit 773 had moved were back since 774; each had an equal or newer counterpart and no importer. Removed, and added to `MOVED` in `guard.py`:

| Removed from `🧪️tests/` | Counterpart |
|---|---|
| `🌊️flow-exports/🧱️expect.ts` | `🌊️flow-exports/🧱️expect/🟦️.ts` (newer) |
| `🌊️flow-obstacles/🧱️mesh.ts` | `🌊️flow-obstacles/🧱️mesh/🟦️.ts` |
| `📏️print-size/🧰️d3-format.d.ts` | `🧰️support/d3-format.d.ts` |
| `🧍️plan-projection/🐍️.py` | `🧰️support/🐍️oracles/📏️plan-span.py` |
| `🖊️dwg-format/🦀️.rs`, `🖊️dwg-reopen/🦀️.rs` | the cargo tests of the DWG crate (`🧪️cargo/`, differing only in include paths) |

The two rust entries were also dropped from `🏗️build/🔬️test-file/🔣️.json` (`uncompiled`) and `🧭️test-registration/🧪️tests/orphans.json`.

**`react/🧪️playground-tabs`** was not a test fault: the component lacked what `FINISH-STAFFAGE-END-TO-END/usability.md` (15 December) describes. Fixed in `🔨️modules/🧪️playground/🟦️.tsx`: the next figure is placed clear of the others and wholly on the ground (half widths of both, so an 8 m house no longer starts at -2.5 m), and Copy link and Export SVG are in the page header with progress and results directly below. The unused `playground.share` message is removed.

Proof: `stale-cases.log` (six suites pass), `stale-react.log` (playground-tabs, -compose, -drag, -timeline, downloads pass).

## The playground component had been reverted by a stale put (24 December 2026)

The `nextX` and header fix above is superseded: the newer component existed. The store journals show `🔨️modules/🧪️playground/🟦️.tsx` authored as blob `a1cad8e924` (g1-m03, 16.12. 02:24) and then flapping with the older `8c0f7620e5` (re-put from 16.12. 07:53, committed 17.12.). Restored `a1cad8e924` byte for byte (nothing later existed): footprint placement, room below the ground line, header actions, houses placeable once their drawing is loaded. `playground.share` is used again and restored in both languages. The scenario "Fit an asymmetric building site" now has a test (section and plan, `slope-cantilever-house`), red on the reverted component, green now.

Scan of `🎯️targets/⚛️react` and `🔨️modules` (399 paths, git history plus all store journals; the `.cache/f/lost` store holds nothing of them): "current content older than a newer version" hit five more files, none restored. `i18n/*/🧱️core.ts`, `📚️catalog-loading` and `🗂️grid-scroll` differ by one trailing blank line that g1-server added and removed within two minutes on 18.12. `📤️export/🗜️zip/🟦️.ts` has a newer put of today (g1-m21, the framework ZIP writer) that has not reached this machine while replica sync is off; it is not a revert. Journals may be compacted, so versions older than them and never committed cannot be seen.

Proof: `asym-red.log`, `asym-green.log` (playground-tabs 26/26, -compose, -drag, -timeline, downloads, language-selection, measure, flow pass). Replica sync is off here: after it resumes, check `repo replica conflicts` for the component.
