# Energy BESTEST Gate

Source and fixture audit, 2026-12-01. Native simulator comparison remains pending.

The independent Python audit in `audit-energyplus-reference-inputs.py` passed. It matched the weather SHA-256, checked all 8,760 unique EPW timestamps, and recomputed annual totals, peak or extremum hours, and applicable means for the eight conditioned and two free-float references directly from the hourly arrays. All registered reference inputs matched their recorded aggregates within their published precision.

## Registered comparison

The owner is `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. Its `🧪️tests/🏛️simulate-bestest-energyplus/🥒️.feature` registers `annual-energy-600` at long level; the Rust adapter registers both roles under that exact expanded ID. The repository test entry documents `cases <owner> long --case <complete authored directory name>`; the candidate bounded case command, from repository root, is:

```
repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📜️script.ts cases '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any' long --case '🏛️simulate-bestest-energyplus'
```

This selects the entire authored feature, not just 600: long includes eight annual, two peak and two free-float simulations as well as quick cases. No exact scenario selector was established in this audit. Confirm admission and budget before running; do not describe the command as a single-simulation gate. The adapter verifies committed case 600 model bytes equal the current builder before simulation, parses the shared EPW, runs the native engine with three warmup days, writes `⚙️semio.json`, and judges annual heating against 20% and cooling against 10% relative tolerance. It reports deviations on failure; successful per-metric values must be extracted from the subject artifact and reference. The adapter computes the weather digest but does not itself compare it to the reference digest, so compare those explicitly.

## Fixture evidence

The committed `🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw` has 8,768 lines (eight EPW header lines plus 8,760 hourly records) and SHA-256 `1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f`; this equals the digest recorded in `🏛️bestest-600/🔮️energyplus.json`. That reference identifies EnergyPlus 25.2.0 via honeybee-energy 1.123.32, honeybee-openstudio 0.7.2 and OpenStudio 3.11.0, case 600, 60-minute timestep; annual heating is 4324.7442 kWh and cooling 6044.0586 kWh. Its hourly temperature, heating, cooling and transmitted south solar arrays each contain 8,760 values. These structural and digest checks establish matching committed inputs, not independent validation of physical correctness or current builder parity. No reusable native result was found in the tracked fixture inventory. The oracle is reusable, but it does not constitute a native comparison result.

The feature explicitly excludes semio hourly heating/cooling traces, cases 630/650/930/950 simulations, case 960 and analytical series. Other registered metrics remain separate gates. The regenerate target modifies fixtures and is not validation.

## Editor publication scope

`✏️editor/🧪️tests/🔬️unit/🧵️dispatch-scrub-and-run-laws/🦀️.rs` contains `a_completed_simulation_run_finalizes_without_changing_the_document_or_history`: it starts the editor simulation, pumps framework publication to final state, checks the simulation window and final quality tier, and asserts document bytes and history unchanged. This is a mounted native editor law, not a browser user journey or EnergyPlus comparison. Its companion cases cover actions, cancellation, stepping and restart. The demonstrator acceptance suite names `energie run-cancel`, a browser lifecycle check; inspect its current execution and results before claiming a completed publication/results journey.

The registered `@semio-tech/energy-model-rs:verify-publication-native` executes publication source oracle and exact native publication/retirement laws, while `verify-results-native` is a distinct result-reading gate. These cover storage/publication contracts, not actual editor interaction or annual physical accuracy. No tests were run in this audit.
