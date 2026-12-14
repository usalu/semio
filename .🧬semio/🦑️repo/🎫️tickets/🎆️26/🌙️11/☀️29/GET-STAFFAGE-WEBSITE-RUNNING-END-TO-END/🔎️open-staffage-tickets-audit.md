# 🔎️ Open Staffage Tickets Audit (2026-12-12)

Read-only audit. No file was edited except this report. No build, test, proof or ticket operation was run. Catalog paths below are relative to the repo root; `C` = `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog`.

Scope: the four open tickets of `🌙️11`, plus the cross-check of `☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🚀️deploy-2026-12-10.md`.

Method and limits:
- Read in full: each `🎫️ticket.json`, the `📌️important/📝️.md` files (all empty), `REFIT` `🧾️refit-A.md` and `🧾️refit-B.md`, `📝️status.md`, `📝️volume-cure.md`, `🗂️work-board.md`, `📋️brief.md`, `📝️reopen-2026-12-09.md`, `📝️authoring-components.md`, `audit-lost-work.md`, `🚀️deploy-2026-12-10.md`.
- ENGINE-NEUTRAL has about 70 markdown files and the plant wave 20. The remaining ones were searched for open-item markers (`not run`, `open`, `remaining`, `not done`) and their open-item lines were read. They were not read end to end.
- Checked today against disk: the four EXACT proof hashes, the sha-256 prefixes of the 17 refit-A "after" records, the existence of the 67 vegetation folders and of the 12 open plant files, the sizes of `rowan` and `tulip-tree`, and a search for `check-release-artifact*` in the whole repo.
- File mtimes were not used as evidence. All catalog files were written in one replication window (2026-12-11 12:51 to 13:06), so mtimes reflect replication, not landing.

## Summary

| Ticket | Verdict | Remaining |
|---|---|---|
| `☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT` | open | 34 people: no complete proof for any; 2 ops pending; 17 lane-B people without results; whole-catalog silhouette rerun not run |
| `☀️22/STAFFAGE-PLANT-COLLECTION-WAVE` | open | 12 plants with 102 volume findings, none validated as a whole; rowan and tulip-tree rewrite (`restyle.ts`) not run |
| `☀️29/EXACT-STAFFAGE-DRAWINGS-IN-EVERY-POSE` | done, can be closed | Only the administrative `ticket.close` |
| `☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE` | open (the deploy report's "closed" is wrong) | Long suites not run, no `repo run` pass of the 3D tests, GPU test skipped, 3 component gate misses |

---

## 1. REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT

Verdict: open.

Scope fact: the 34 people are the disjoint union of lane A (17) and lane B (17). Lane C (`🧰️refit-C`, no report) covers 22 people, six of them from lane A (`construction-worker-with-shovel`, `jogger`, `leaning-person`, `person-stretching`, `person-sweeping`, `photographer-with-camera`) and 16 from lane B. Lane C does not include `worker-with-pallet-jack`.

Pre-refit state (lane B, measured 2026-11-29): 17 people with 66 distance checks above 75 % of their limit. Lane A: 74 checks above 75 % before, and 33 at 100 %.

### Remaining items

1. Lane A, `🧾️refit-A.md` is an interim report (line "INTERIM (14:37)"; section 4 says "Interim: see the status line").
   - `person-carrying-ladder`: no proof at all (gate, scan, guard, check CLI, matrix, model-catalog all "–"; after values "–"). Open.
   - The other 16: check CLI and guard recorded as clean. Matrix recorded only for `jogger` (70 of 252 cells ok, 0 fail, model-catalog 3 passed) and `person-stretching` (the report says 252 fail; lane C's `matrix.txt` says 0 ok, 0 fail, 252 `group-drift`). Both are not clean.
   - Digests: the "after" sha-256 prefix in the report matches the file on disk for only 3 of 17 (`barista`, `courier-with-hand-truck`, `person-checking-watch`). The other 13 differ. Lane C rewrote six of these people later (its matrix digests match the disk for four of them). The seven others (`basketball-player`, `cyclist`, `parent-with-stroller`, `person-hanging-laundry`, `person-with-guide-dog`, `person-with-white-cane`, `picnicker-sitting-on-ground`) have no explanation in the reports. Treat the lane-A proof table as unverified until re-run.
   - Repro (`A/repro.sh`): "not run yet" (ops applied to the lane-A starting file are not re-derived).
   - Two checks listed as not clean: `person-with-guide-dog` (IoU elevation 0.9947 to 0.9937) and `person-with-white-cane` (IoU elevation 0.9912 to 0.9887). These are IoU losses, not distance violations. Accepting them needs a decision.
2. Lane B, `🧾️refit-B.md` has no results. Sections 3 (`RESULTS`), 4 (`NOT_REACHED`) and 5 (`CATALOG_FILES`) still contain template placeholders. Open for all 17 people: `pregnant-person`, `presenter-at-flipchart`, `schoolchild-with-backpack`, `seated-office-worker`, `sleeping-person`, `standing-phone-user`, `sunbather-on-towel`, `surveyor-with-total-station`, `teenager-with-headphones`, `tennis-player`, `tour-guide`, `traveller-with-rolling-suitcase`, `waiter-with-tray`, `walking-commuter`, `waving-person`, `worker-with-jackhammer`, `worker-with-pallet-jack`.
3. Lane C (`🧰️refit-C`, no report), `resume.sh` is the closing pass:
   - `land`: `traveller-with-rolling-suitcase` and `worker-with-jackhammer` are still in `🧰️refit-C/ops-next/` (not in `ops/`). `🗑️generated/C/log/land-jack-1.log` ends with exit 143 after a capacity wait.
   - `matrix`: only four people have a current matrix record in `🗑️generated/C/final/matrix.txt`: `construction-worker-with-shovel` (0 of 252 ok, 168 `group-drift`, 84 `range-end`), `jogger` (70 ok, 182 `group-drift`), `leaning-person` (196 ok, 56 `group-drift`), `person-stretching` (0 ok, 252 `group-drift`). `person-sweeping` was cancelled. Matrix still missing for the other 18 people of `people.txt`.
   - `suites`: `🧊️model-catalog` for the people and whole-catalog `🧊️catalog-silhouette`: not recorded as run.
   - `worker-with-pallet-jack` is in no lane's `resume.sh` list. Someone must add it or run it by hand.
4. Whole-catalog silhouette rerun: pending (ticket status line of the deploy report).
5. The deploy report says "20 of 34 people refit and landed; `traveller-with-rolling-suitcase` and `worker-with-jackhammer` remain". The two named items are confirmed by `ops-next`. The count of 20 is not supported by any report; it cannot be derived from the files.
6. `📌️important` is empty.

### Catalog files (34)

`C/👤️humans/<id>/🔣️.json` for: `barista`, `basketball-player`, `construction-worker-with-shovel`, `courier-with-hand-truck`, `cyclist`, `jogger`, `leaning-person`, `parent-with-stroller`, `person-carrying-ladder`, `person-checking-watch`, `person-hanging-laundry`, `person-stretching`, `person-sweeping`, `person-with-guide-dog`, `person-with-white-cane`, `photographer-with-camera`, `picnicker-sitting-on-ground`, `pregnant-person`, `presenter-at-flipchart`, `schoolchild-with-backpack`, `seated-office-worker`, `sleeping-person`, `standing-phone-user`, `sunbather-on-towel`, `surveyor-with-total-station`, `teenager-with-headphones`, `tennis-player`, `tour-guide`, `traveller-with-rolling-suitcase`, `waiter-with-tray`, `walking-commuter`, `waving-person`, `worker-with-jackhammer`, `worker-with-pallet-jack`.

### Verification commands recorded in the reports

- Lane A: `A/chain.sh`, `A/light.sh`, `A/prove.sh`, `A/repro.sh`, `A/check.sh`, `A/where.sh`, `A/look.sh`, `A/pair.ts`. Chain runs use `repo capacity run --memory=1300`, and model-catalog with `--memory=2700` and `SEMIO_STAFFAGE_MODEL_ASSETS=<id>`. Per person: `MR/gate.ts --soft`, `🔎️scan.ts`, `MR/measure.ts`, check CLI (`✓`).
- Lane B: `FB/guard.sh`, `FB/look.sh`, `F/margins.py`, `FB/final.sh`, `FB/prove.sh`, `FB/long.sh`, `FB/q.sh` (queue wrapper around `repo capacity run`).
- Lane C: `resume.sh land | matrix | suites`, which runs `lands.sh`, `matrix.sh` and `suites.sh model-catalog catalog-silhouette` through `repo capacity run --memory=1000`, `800` and `2500`.

### Next action (for the dev to decide)

Do not close. Re-derive the lane-A digests against the disk, run the `person-carrying-ladder` chain, land the two ops in `ops-next`, run matrix and model-catalog for the 18 people and for `worker-with-pallet-jack`, fill the lane-B report, then run the whole-catalog `catalog-silhouette`.

---

## 2. STAFFAGE-PLANT-COLLECTION-WAVE

Verdict: open.

State: 51 new plants in the catalog (67 vegetation folders, confirmed on disk). The 11-23 close summary says all 67 pass the check CLI and three-views. The 11-29 reopen was limited to the volume-rule findings of PW-01 to PW-09 (27 plants).

### Remaining items

1. Twelve plants keep volume-rule findings (`📝️volume-cure.md`, table "Still open"). Their findings sum to 102 (before the 12-10 pass, unchanged since):

| Plant | Findings | Open point |
|---|---|---|
| european-beech | 9 | Candidate passes all 9 cross-scale views; whole-asset validation not run |
| horse-chestnut | 7 | Candidate passes; whole-asset validation not run (the combined run exceeds 15 min) |
| common-ash | 9 | Candidate passes; whole-asset validation not run |
| norway-maple | 10 | Candidate passes; whole-asset validation not run |
| sycamore-maple | 9 | Candidate passes; whole-asset validation not run |
| field-maple | 8 | Candidate passes; whole-asset validation not run |
| european-larch | 9 | 1:500 grows from 12 to 99 solids; needs judgement against `volumes-monotonic` |
| norway-spruce | 3 | 1:50 tiers kept; plan missed by 1 mm (110 vs 108.8); not validated |
| hawthorn | 9 | Candidate carries 7 limbs (`--wood ^limb-[0-9]+$`); fixed `typify.ts` never run |
| black-alder | 11 | Needs `--wood '^(stem-3\|limb-[0-9]+)$'`; not run |
| stone-pine | 11 | 1:100 `joint-pl-e2` is 17.5 mm outside (limit 15); reading only, not measured |
| olive-tree | 7 | 1:200 plan 171 vs 172.5 mm (tight); candidate waits for whole-asset validation |

2. `rowan` and `tulip-tree` were shipped in the first pass with the JSON writer bug: the catalog files are now 30,494,786 B and 25,776,747 B (the volume-cure report says they were 8.7 MB and 8.4 MB). `restyle.ts rowan tulip-tree` has not run. Open.
3. The `typify.ts` gap fixes (regions, loose masses, `--wood`, outlets, plan silhouette) and `cure.sh` were written in the 12-10 second pass but none has run. `hawthorn` is the first step.
4. Host blocker: capacity queue. The report requires `sudo killall fseventsd` on the host (operator action, not run here).
5. Silhouette guard: the 11-23 close summary says it was not measured to the end for the plants. Per-plant probes are cited (PW-07 measures every scale and view; PW-10 to PW-17 cite `probe.ts` and `catalog-silhouette`), but no whole-catalog `catalog-silhouette` run over the 51 plants is recorded.
6. Judgement notes, not blockers: PW-03 (foliage reads as bubbles, flower and yield counts are estimates), PW-07 (stylised straight tier edges), PW-10 (strokes described as "torn" and "pinnae" in places), PW-11 (pads without rounded rim, yucca sparse), PW-02 ("seven rings" text in 1:500 beech, actually eight).
7. Work-board coordinator steps (manifest rows, collections, staffage suite, site build, delete `🗑️generated`, close): the 11-23 summary says the manifest and eight collections are in place. Build and suite status and the `🗑️generated` cleanup are not recorded.

### Catalog files

`C/🌳️vegetation/<id>/🔣️.json` for the 12 open plants above, and `tulip-tree`, `rowan` (cured, bloated, needs `restyle.ts`). Already cured: `english-yew`, `dawn-redwood`, `fig-tree`, `honey-locust` (11-29).

### Verification commands recorded in the reports

- Staffage check CLI: `🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file <asset json>` with pinned bun, 9 samples per clip (PW-10 to PW-17).
- Probe: `repo tools exec bun -- probe.ts --file <asset json>` (PW-10 to PW-17; the script lives in `🧰️scripts/FIN-B/probe.ts`).
- Volume validator: `r3-validate.ts --volumes` and `r3-validate.ts vegetation/<id> --catalog-only --volume` (volume-cure).
- Volume-cure scripts in `🧰️scripts/volume-cure/`: `findings.sh <label> [plant...]`, `validate.sh <label> <plant>` (`CATALOG=1` for the catalog file, `INSIDE=1` to skip the request), `cure.sh <plant>`, `pair.ts`, `pairs.sh`, `sil.ts`, `cover.ts`, `lobes.ts`, `peek.ts`, `view.ts`, `restyle.ts`. Each runs in one `repo capacity run` request.

---

## 3. EXACT-STAFFAGE-DRAWINGS-IN-EVERY-POSE

Verdict: done. The ticket can be closed. Closing is the dev's call (`📝️status.md` says so; `🎫️ticket.json` still says `open`).

Verified today: the sha-256 prefixes of the four catalog files equal the proof records in `📝️status.md`:
- `C/🌳️vegetation/agave/🔣️.json`: `e1547f4dac8712cf`
- `C/🌳️vegetation/date-palm/🔣️.json`: `9000e360bb309146`
- `C/🌳️vegetation/hosta-clump/🔣️.json`: `4e4977186078a26d`
- `C/🌳️vegetation/bamboo-clump/🔣️.json`: `55fd0b61a70e70f6`

### Remaining items

- None requiring geometry. Documented, deliberate exceptions: 21 `unavailable` cells for `hosta-clump` at 1:500 (`below-printable-feature`), and unfilled `poly` strokes (not leaves) listed in the status table.
- Note: `🗑️generated/proof/` and `suites.txt` cited in `📝️status.md` are not in the ticket folder (deleted per the cleanup rule). The proof itself cannot be re-read. The hashes match, so this is an evidence note, not a gap.

### Verification commands

`📝️status.md` records results, not command lines. Its proof chain is: gate (0 hard findings), scan, silhouette, validate, three-views, EXACT lattice comparison, POSES in every non-key pose, model-catalog 3 of 3, dependent suites (body-shape 26, polygon-union 47, loft-shape 29, schema-conformance 44, chain-state 20, representation-copied 8, depth-order 5, solid-placements 3, model-silhouette 24, asset-validation 85, three-views 775, model-exports 18, model-digests 43), and `catalog-silhouette` exit 0.

---

## 4. ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE

Verdict: open. The ticket's `status` is `open` and there is no close after the 2026-11-29 reopen. The 2026-12-09 reopen fixed the reds, but its goal was "run all engine 3D tests to the end", and that is not met.

Met (per `📝️reopen-2026-12-09.md`): React target 452 passed, 0 failed, 1 skipped (48 of 48 files); library export and model modules 137 passed, 0 failed, 17 skipped (level-gated, `quick` 81 passed); Python consumer 67 OK under a real manim env. Cures were in code or stale tests (`_digest_label` macOS symlink, `--lang` to `--language`, clock tests, grid-scroll text).

### Remaining items

1. Long catalog-wide suites not run: `three-views`, `model-scales`, `model-batch` and others ("hours each"). Last green was 2026-11 (`🗑️generated/suites/summary.txt`, `final-integration.md`).
2. `repo run @semio-tech/framework-3d-js:test` not completed. The reopen used the pinned bun vitest runner instead. `repo-graph-3.md` records `Executable not found in $PATH: "node"` on this Mac; re-checked only as recorded there.
3. The kernel GPU test (`🧪️tests/🔶️gpu`, Chromium WebGL2) is skipped (`model-viewer.md`).
4. One React test skipped, not named in the reopen report.
5. `📝️authoring-components.md` (2026-12-11 15:54, after the reopen): three of 18 component volumes miss the IoU gate:
   - `panel-radiator`: elevation 0.468
   - `sectional-garage-door`: elevation 0.320
   - `spiral-stair`: elevation 0.687, front 0.732
   Cause given: 2D drawings draw parts as open polylines or leave cavities empty; the bodies were not distorted. These are architecture components, not staffage. The ticket description ("every staffage") does not clearly cover them, so the dev must decide whether they are in scope.
6. `lateral-ambiguous` people findings were "left to the other agents" (reopen). Their owner is not named. This overlaps the REFIT catalog files.

Volume JSON sources for item 5: `volumes/components/<slug>.json` with generators `<slug>.py` (paths as written in `📝️authoring-components.md`; the folder is not under `C`).

### Verification commands

- `reopen-run.sh` (one `repo capacity run` request, vitest through the pinned bun, output in `🗑️generated/reopen`), `reopen-all.sh`.
- Python through `run-mac.sh` (native prefix and pinned `uv` of `📝️python-manim.md`).
- Components: `authoring-components-validate.ts` (Ajv schema, `validateAsset` volume rules, pose evaluation), `volume-check.ts`, and `authoring-components-run.sh <slug> [pose ...]` for splicing.

---

## 5. Cross-check of `GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🚀️deploy-2026-12-10.md`

| Deploy claim | Audit finding |
|---|---|
| ENGINE-NEUTRAL "closed" | Wrong. `ticket.json` is `open`, the 2026-11-29 reopen goal is not met (section 4) |
| EXACT drawings "closed, nothing left" | Correct. Done, can be closed (hashes match today) |
| REFIT "open: 20 of 34 landed; traveller and jackhammer remain" | Open is correct. The "20 of 34" is not supported by any report. The two named pending items are confirmed by `ops-next` |
| Plant wave "open: tulip-tree and rowan cured; 12 plants keep findings" | Correct. Also: `rowan` and `tulip-tree` catalog files are still in the pre-`restyle` bloated state (sizes above) |
| `check-release-artifact.mjs` verified | Not found anywhere in the repo (`find` over the repo returned nothing). `audit-lost-work.md` (2026-12-11) also reports it ABSENT. Its verification claim cannot be backed by a file in the tree |

The website ticket itself was reopened on 2026-12-12 with these four tickets in scope. It stays open until they are closed or finished.

## 6. Summary of actions for the dev

- Close now: `☀️29/EXACT-STAFFAGE-DRAWINGS-IN-EVERY-POSE` (dev's call).
- Keep open: REFIT (section 1), plant wave (section 2), ENGINE-NEUTRAL (section 4), and reconcile the deploy report's ENGINE "closed" and the unverified `check-release-artifact.mjs` claim (section 5).
- Operator actions outside this audit: `sudo killall fseventsd` on the host (plant wave, section 2), and a decision on whether the three architecture components in ENGINE-NEUTRAL are in scope (section 4).
