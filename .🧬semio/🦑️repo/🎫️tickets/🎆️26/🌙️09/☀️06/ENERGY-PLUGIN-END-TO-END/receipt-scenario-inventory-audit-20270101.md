# Receipt v36 does not bind the full scenario inventory

Read-only source audit. The 60 files currently below acceptance/scenarios are discovered by acceptance/run.ts:17-29; the program only rejects an empty directory and duplicate IDs among files it actually discovers. finishScenarioEvidence ensures each discovered scenario records at least one check but cannot detect a missing scenario file. A full run after a missing unrelated scenario such as 92b-visibility.ts can therefore complete with the remaining 59; site/accept-on.ts checks named feature subsets and gate exits, but v36 receipt stores only the fixed 13 gates and five candidate release-file hashes. site/stage-release.ts compares that receipt without any scenario inventory or report evidence. Thus the current source permits acceptance with an absent scenario. No browser run or claim that this occurred.

Acceptance report source acceptance/lib.ts:218-220 emits {url, execution, passed, failed, missing, checks:[{scenario,id,ok,detail,missing?,result}], measures, errors}. A green full report should have execution.scope=full, failed=0, missing=0, a nonempty all-passing check set for each explicitly required scenario ID, and no unknown/duplicate scenario identity in the inventory. Individual scenarios may legitimately contain multiple checks; uniqueness is about declared scenario IDs, not check rows. Bind the independent authored ID inventory and successful report evidence to the release receipt (and bump v36), and require exact inventory at discovery and verification; avoid deriving the expected list from the files being checked. Extend site/accept-on.test.ts and site/stage-smoke.ts:58-60, where v36 is a literal. Negative neutral cases: one absent ID, duplicate ID, empty scenario, failed or missing check, old v36 receipt, unchanged matching candidate and upgrade; all must be refused where applicable. A genuine browser suite is still required.

Current 60 source ID inventory (dynamic names in the two ventilation law JSON files):

- 00-boot.ts: boot
- 05-imported-weather.ts: imported-weather
- 05b-invalid-weather.ts: invalid-weather
- 05c-portable-weather.ts: portable-weather
- 06-large-model.ts: large-model
- 08-single-host.ts: single-host
- 09-site.ts: site
- 09b-site-elevation.ts: site-elevation
- 10-examples.ts: examples
- 20-selection.ts: selection
- 21-painted-preview.ts: painted-preview
- 30-edit-undo-reload.ts: edit
- 40-run.ts: run
- 50-exchange.ts: exchange
- 50b-svg-export.ts: svg-export
- 60-language-keyboard.ts: language
- 70-weather.ts: weather
- 72-authoring.ts: authoring
- 73-long.ts: long
- 74-library.ts: library
- 76-problems.ts: problems
- 78-draw.ts: draw
- 79-central-air.ts: central-air
- 79b-central-air-exchange.ts: central-air-exchange
- 79c-ventilation-preview.ts: ventilation-design-preview
- 79d-ventilation-edit-history.ts: ventilation-live-edit-history
- 80-results.ts: results
- 81-freshness.ts: surface-freshness
- 81-results-during-run.ts: resultsrun
- 81-two-runs.ts: tworuns
- 82-import.ts: import
- 82-notice-probe.ts: notice-probe
- 82b-schedule-import.ts: schedule-import
- 83-edit-while-running.ts: editrun
- 84-german.ts: german
- 85-switch-and-run.ts: switchrun
- 86-keyboard.ts: keyboard
- 88-appearance.ts: appearance
- 90-weather.ts: epw-import
- 91-multi-edit.ts: multi-edit
- 92-view.ts: view
- 92b-visibility.ts: visibility
- 92c-zone-arrangement.ts: zone-arrangement
- 93-schedule.ts: schedule
- 93b-holiday-schedule.ts: holiday-schedule
- 93c-schedule-lighting.ts: schedule-lighting
- 94-guidance.ts: guidance
- 95-findings.ts: findings
- 95-new-file.ts: new-file
- 95a-document-custody.ts: document-custody
- 95b-checkpoint-recovery.ts: checkpoint-recovery
- 95c-stored-version-copy.ts: stored-version-copy
- 96-layers-site.ts: layers-site
- 96-saved-picture.ts: saved-picture
- 97-sizing-hours.ts: sizing-hours
- 98-chart-hover.ts: chart-hover
- 98b-units.ts: units
- 98c-parametric.ts: parametric
- 98z-stored.ts: stored
- 99-console.ts: console
