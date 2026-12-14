# 📝️ sonnet-test-lineage (2026-12-12)

Scope: every file under `🎓️teaching/🏛️architecture/🧍️staffage/` (3 172 identical, 5 050 local-only caches, 76 differing) against the replica journal (`/Volumes/semio-store/v1`, 66 741 events since 8.12, newest bootstrap snapshot 12.12 03:27 as base).
Scripts (`🧰️sonnet-test-lineage/`): `classify.py` (fold head, classify), `judge.py`, `reverts.py`, `m03.py`, `folder.py`, `restore.py`, `restore2.py` (backup + byte-exact restore, lists in `restore-list.json`, `restore2-list.json`), `run.sh` (capacity runner).
Backups: `🗑️generated/sonnet-test-lineage/backup/` (every replaced or removed file, `manifest.json`, `manifest2.json`).

## Key finding: base pointers lie, content decides
The brief's rule "local is an ancestor of head, so restore head" is wrong for most of the 50 "stale-ancestor" files. The head is a chain of reverts:
- g1-m03 (this Mac) wrote the contract wave on 10.12 14:30 (`@capability`, `@id`, `@mode` tags, `defineTestAdapter`, `def adapter()`).
- g1-server, g1-m08, g1-m11, g1-m14 re-put the pre-contract versions with `base:null` (10.12 to 11.12 06:07), the server later re-put the contract features.
- g1-m05 at 11.12 19:09 put old `🐍️.py`/`🟦️.ts`, g1-server 19:47 restored the contract adapters (base set), and g1-m05 at 11.12 20:15 to 20:18 reverted 49 `🥒️.feature` files to the pre-contract text (base = the contract blob, so a by-base walk calls the revert "newer").
So: head is right for `🐍️.py`/`🟦️.ts` (19:47 server), wrong for the 49 features (20:15 m05 revert). Judge: contract markers (`@capability` first line, `@id-`, `defineTestAdapter`, `def adapter()`), blob size, origin and base. Tolerance, assertions and fixtures were never touched.

## Table (classification, evidence, action)
| Class | Count | Files | Evidence | Action |
| --- | --- | --- | --- | --- |
| identical to head | 3 172 | rest | sha equal | none |
| stale (local older than head, head is the contract/newer version) | 12 | `🧪️tests/{⏳️thermal-transient 🐍️.py 🟦️.ts, 🌐️thermal-multiview 🐍️.py, 🍃️leaf-transpiration 🐍️.py 🟦️.ts, 🎨️structure-legend 🟦️.ts, 🚀️export-performance 🐍️.py, 🛋️pmv-comfort 🐍️.py 🟦️.ts, 🦴️forward-kinematics 🟦️.ts, 🫕️phase-change 🐍️.py}`, `🎯️targets/⚛️react/🔨️modules/🧪️playground/🟦️.tsx` | local = m05 19:09 old put (or 11.12 03:34 server for playground), head = server 19:47 / 12:42 with adapter, `fitGround`, `MAX_GROUND_M` (both exist locally) | restored head blob byte-exact (`restore.py`) |
| head is a stale revert, local was the same revert (contract text exists only in earlier blob) | 21 | features of `🌡️thermal-span 🌤️reference-environment 🍃️leaf-transpiration 🎞️clip-sampling 📐️plan-dimension 🖊️line-hierarchy 🛋️pmv-comfort 🦴️forward-kinematics 🧊️thermal-scenarios 🫕️phase-change 🫀️two-node-gagge 🫁️respiration`; `🟦️.ts` of `🫀️two-node-gagge 🫁️respiration 🧿️exposed-normals 🪞️representation-copied 🪤️volume-traps`; `🐍️.py` of `🧿️exposed-normals 🪤️volume-traps 🫀️two-node-gagge 🫁️respiration` | `reverts.py`: m05 20:15 put with base = contract blob and dropped markers; server/m14 blind re-puts of the pre-contract adapter | restored the latest blob with the most contract markers (`restore2.py`; origin in `manifest2.json`) |
| local newer than head (head is m05 revert, local = contract) | 39 features | `{☁️condensation ♾️physical-invariance ⚖️equilibrium 〰️path-flattening 🌀️parcel-jet 🌉️simply-supported 🌡️blackbody-exchange 🍃️penman-monteith 🎨️thermal-legend 🏗️cantilever 🏗️rigid-trees-3d 💧️vapour-pressure 💨️transport-assets 📏️print-size 📐️dimension-clearance 📐️dimension-leader 📑️multiview-sheet 📕️pdf-reopen 🔗️region-merge 🔤️caption-fit 🔬️feature-width 🙈️visible-feature 🚀️export-performance 🚰️hydronic-coupling 🤐️textless-depiction 🦶️centre-of-pressure 🦶️foot-plant 🧊️axial-twist 🧊️depth-order 🧊️lateral-spread 🧊️member-solid 🧊️three-views 🧍️front-projection 🧍️two-foot-stance 🧭️representation-resolution 🧾️legend-units 🪞️representation-copied 🪢️tied-canopy}/🥒️.feature`, plus `🏃️inertial-consistency` `🥒️.feature` `🟦️.ts` | local sha = base of the m05 revert, 3 to 8 times larger, tagged | kept. The store head is wrong; the next publish of these files from this tree supersedes it (see Open) |
| local newer unpublished (sha in no put) | 5 kept | `🌐️site/🧪️tests/🧳️deferred-payload/🟦️.ts` (types the vite plugin, mtime 12.12 05:03), `🎯️targets/⚛️react/🔨️modules/🏠️overview/🟦️.tsx` (`rowWeightsOf`, mtime 12.12 04:55), `🗂️catalog/🧱️components/sectional-garage-door/🔣️.json` (mtime 12.12 05:29, 6 plan paths more) | diffs read, mtime after head | kept |
| not touched (claimed or off limits) | 18 | depiction `🟦️.ts`, `✂️section`, `🏛️drawing`, `📏️agreement`, `🔭️views`, `🗂️catalog/🏠️house/🟦️.ts`, `🧬️schema/🔣️.json 🟦️.ts`, `🧫️fixtures/🏠️house-*`, `🧪️tests/🏠️house-*` (claims fable-stacked), rowan, tulip-tree, leaning-person, traveller-with-rolling-suitcase, worker-with-jackhammer | local not in the journal, claimed or in the exclusion list | untouched |
| concurrent branches | 0 | | no path has a local sha in the journal that is on a branch of the head | none |

## Reds found and fixed at the cause
| Red | Cause | Fix |
| --- | --- | --- |
| `📐️plan-dimension` oracle `jsdom-staffage-svg` does not declare capability `staffage-dimension` | `🔮️oracles/🔣️.json` declared only `staffage-dimension-leader`; the contract feature uses both | added `staffage-dimension` to the oracle capabilities (registry fact, no assertion touched) |
| `🧊️thermal-scenarios` 9 oracle results `null` | `🐍️.py` returned numpy booleans (`np.True_`) that the host `json.dumps` cannot encode (pythermalcomfort 4.8.0, numpy 2.5.4) | `plain()` converts numpy scalars to JSON values in the oracle adapter |
| `🧿️exposed-normals` `left-handed-loft` oracle 0 vs subject 0.63 | `mirrored()` called `invert()` after `apply_transform`, but trimesh 4.12.2 already rewinds a mirrored mesh, so the oracle was inside out | removed the second `invert()` (oracle gives 0.63 = lateral area) |
| taxonomy `🌊️flow-exports/🧱️expect.ts`, `🌊️flow-obstacles/🧱️mesh.ts`, `🎭️style-paint/🧰️shapely-dots.py` | pre-restructure files re-put by the server (11.12 03:26 to 06:07); the `🧱️expect/🟦️.ts` (byte-identical), `🧱️mesh/🟦️.ts` dirs exist and nothing imports the loose files; dots code lives in `🐍️.py` | removed (backup kept) |

## Verification
Native-gate runs: `repo test-file` on features (it runs adapter + oracle + parity under the capacity gate).
- 19 restored folders: 13 pass first run; after the oracle fixes `📐️plan-dimension 🫀️two-node-gagge 🫁️respiration 🪤️volume-traps 🧊️thermal-scenarios 🧿️exposed-normals` pass (`tf4.log`, `tf5.log`).
- Whole `🧪️tests/*` (139 features, `full.log`, taken before the three stray removals had landed in its snapshot): 109 pass, 30 fail (6 244 s).

Still red in `🧪️tests/*`, none caused by a stale lineage and none touched:
- structure/taxonomy of the test-case folder (helpers not yet moved into `<name>/🟦️.ts` folders): `🔭️multiview-coverage` (7 loose `.ts`), `🧊️three-views/🧰️.ts`, `📏️print-size/🧰️d3-format.d.ts`, `🧊️catalog-silhouette/🔍️oracles`.
- adapter never migrated to the contract (no blob in the journal has it): `🖊️dwg-format`, `🖊️dwg-reopen` (rust), `🧊️catalog-silhouette`, `🧊️loft-shape`, `🧍️plan-projection` (python); `🧊️loft-shape` names oracle `numpy-scipy-shapely-staffage-loft-shape` unknown, `🧊️lateral-spread` names profile `staffage-geometry-mm-v1` not declared by its oracle, `🧊️model-glyph-edges` feature has a step line the parser rejects.
- subject vs oracle parity differences (numbers): `🏗️structure-projection 📏️print-suitability 📐️dimension-clearance 📐️paper-dimensions 🔄️continuous-rotation 🔤️caption-fit 🧊️axial-twist 🧊️axonometric-depiction 🧊️chain-state 🧊️model-scales 🧊️solid-sweep`. The modules involved (depiction, structure) are claimed by fable-stacked or edited concurrently, so no change was made.
- deadline exhaustion (`ResourceLoanDeadlineExhaustedV1`, about 310 s) under host load: `🎭️style-schema 📑️multiview-sheet 🦴️lateral-rest 🧊️axonometric-exports 🧊️model-batch 🧊️model-catalog`.
- React suite and site suite: `repo test-file` could not run them (`@semio-tech/assets:build` prerequisite: "Strict inherited partition admission required"); the native vitest run `react` (`🧰️sonnet-test-lineage/run.sh`, config `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`) was queued at the capacity gate for the whole session without being admitted. Last green run (house-rest lane, before the playground restore): 49 files, 462 passed.

## Open
1. The store head still holds the 49 reverted features (10 of them restored here) and the stale loose files. Publishing is the replica's job (retired Mac, see `📝️replica-decision.md`); after the join the three-way merge must pick the local contract features, not the head.
2. Rerun the React suite natively once the gate admits it (the playground file is the only React source changed).
3. Other reds above belong to the migration lanes (taxonomy, contract adapters, parity) or to fable-stacked.
