# Simulation result freshness audit

Read-only source review; no build or runtime test was run. Paths below are relative to `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Finding

The simulation and results windows detect an outdated completed run, but the 3D model and surface export independently consume its indexed payload without checking freshness. After running and editing the model, changing its linked weather, or changing run settings, the simulation window reports outdated and the results window displays an outdated banner; nevertheless the model view can colour the changed model with the old run, and an export can pair old surface values with names looked up from the changed model. Neither consumer identifies those values as stale.

- `✏️editor/🖥️editor-impl/🦀️.rs:297-304` supplies the revision and settings to the simulation/results windows, but the model branch at 299–301 passes any simulation payload directly to `render_period`.
- `✏️editor/🧮️reduce-and-helpers/🦀️.rs:217-220` similarly builds indexed results without checking the run record or revision, then resolves surface names against the current model. `✏️editor/🔀️file-transfer/🦀️.rs:78-100` exports them as current-run results.
- `✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🦀️.rs:242-251,307-315` and `✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs:545-552` use the shared staleness calculation and show a warning.
- `🧵️simulation-session/🧾️record/🦀️.rs:118-123` compares the run's base revision and recorded three simulation settings for complete/finalized runs. A missing current revision or recorded settings is treated as unchanged; whether those values can be absent in an actual render was not established here.

## Suggested repair and acceptance

Apply one shared freshness decision to all result consumers: suppress stale model colouring and refuse stale export with a localized rerun instruction, or explicitly present provenance in both surfaces and exports. The former is the smaller safe fix. Exercise a completed run, a model edit, a linked-weather change, and each simulation setting change; verify warning, no stale colour/export, and restored colour/export after a successful rerun. Include document A → B → A and a rerun in progress to verify payloads belong to the correct run and document; document-switch isolation could not be established from this source review alone. Also test unavailable revision or missing settings rather than assuming freshness.

## Existing coverage and limits

`🧵️simulation-session/🧪️tests/🔬️unit/🦀️.rs:699-707` unit-tests different revision/settings and final versus running/aborted states. `✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🧪️tests/🔬️unit/🦀️.rs:304-307` tests indexed rendering, and `✏️editor/🔀️file-transfer/🧪️tests/🔬️unit/🦀️.rs:58-61` tests no-run export refusal. These cited tests do not connect freshness to model colouring or export, nor establish document-switch isolation. No claim is made about other tests outside the reviewed paths.

## Implemented freshness gate

The model-window colour source and both plain and retained surface-export paths now require a terminal run, available current revision, recorded settings and a matching shared `results_staleness` decision. A stale or unverifiable export is refused with a localized rerun instruction; absent runs retain the existing no-run refusal. The fixture covers model/weather revision changes, all three settings, missing revision/settings, running state and matching rerun. Weather is represented as a changed document revision; cross-document run identity isolation is not established by this fixture.

The Ajv JSON Schema oracle passed all fixture cases in run 20261226T185936274Z-82390-t25iya. A native unit regression reads the same fixture, but compilation and execution were not run because the coordinator has an Energy optimized compiler active. The oracle verifies the fixture, not the Rust implementation or browser behavior.

## Browser regression for stale surface results

Scenario `acceptance/scenarios/81-freshness.ts` loads BESTEST 600, captures its plain per-surface mesh colours, finalizes a new annual run and checks the published colour change, legend and numeric surface CSV. It edits and verifies a zone name, then checks the outdated message, original surface colours, hidden legend, explicit new export refusal and absence of downloads through the rerun. After a second newly identified finalized run, it requires the same visible result colours and CSV values. The name edit preserves the physical model inputs for the latter comparison.

The acceptance command helper now returns the actual Execute result when a command has a form or a visible Execute control. Four managed mock cases exercised failed submission, successful submission and commands without a form in `20261227T103133415Z-77016-otn0yq`, which also loaded the scenario. The scenario has not been run on a browser candidate. It covers the model-edit path; the settings and weather changes retain the separate source-level fixture coverage above.
