# Acceptance quality gate preparation

Managed Bun smoke run `20261227T045651787Z-22104-s1s83q` loaded the actual weather, import, guidance and new-file scenario modules with all transitive imports and validated their exported scenario contracts. It did not launch a browser.

After the later acceptance edits, managed run `20261227T090536399Z-29685-8vpw2u` loaded the valid and invalid weather, simulation lifecycle, import, guidance and new-file cases together and checked that their scenario IDs are distinct. All six still need browser execution on the matching release.

Run the weather, file exchange, and new-file cases separately against the exported candidate. Each acceptance invocation starts with its automatic boot check and a fresh browser context. Keeping these cases separate prevents a weather binding, document archive, or current model set by an earlier scenario from influencing the next case. Run language and results together as in the earlier installed-checkout verification to preserve comparability.

Scenario 05 previously accepted page-wide completion text without proving that the shortcut started a new simulation; it ignored the result of waiting for the old completion to disappear. It now follows the existing annual-run oracle: capture `energy-run` identity, require a changed identity, and require completion in the corresponding live region. Failed switching or reopening stops the later simulation assertions. The same-profile reopen checks a retained local link; it does not prove that an exported file carries the EPW bytes to a different profile or machine, nor does it test source removal or replacement.

Scenario 82 previously ignored the result of opening an export and switched between BESTEST 600 and 900, whose surface names overlap. Before each reopen it now checks that the distinct gbXML fixture with `a-south` actually opened, checks the export chooser, and waits for BESTEST names while requiring the gbXML marker to disappear. Content counts and IDF version checks are unchanged.

Scenario 94 verifies the empty-model guidance labels and keyboard actions, not the content or usability of a separate help/manual surface. The German probe now activates both German file chooser starts and checks the EPW accept filter, matching the existing English interaction checks. Separate bilingual help content and navigation remain uncovered. EPW cancel, replacing or deleting a kept file, cross-profile export portability, and persistence-failure handling also remain uncovered; no claim is made for those requirements.

All three changed TS scenario files passed `Bun.Transpiler` syntax checks through `repo tools exec --light bun`; no browser, full type check or release build was started. Actual UI behavior remains for the managed acceptance run.

## Simulation lifecycle acceptance

Scenario 40 used a page-wide running pattern that also accepted a finalized simulation, and an older completion announcement could satisfy either annual run. The updated case waits for the selected BESTEST model, observes a new identity and an active state in the simulation's live region, and checks that cancellation is acknowledged for that same identity. Each annual restart now uses the existing identity-bound completion helper. The model mesh and meter checks still exercise the resulting preview. The actual scenario and its imported helpers loaded through managed Bun in `20261227T082334145Z-96516-bsei6d`. Browser execution remains pending on the matching release.


## New file acceptance

The active frozen source `/Users/ueli/.l/1123/c/73884f0ba0a8` and live Energy renderer both implement File → New / Datei → Neu. The command creates an empty new app instance, keeps it and switches to it while the prior session is checkpointed into local documents. Its command fixture declares New / Neu and Untitled / Unbenannt. The local-document dialog declares Recent Documents… / Zuletzt verwendet…, exposes its document identity via `data-document-open`, and marks the active document `aria-current=true`. These are authored contracts, not proof of the staged runtime.

Existing scenario 94 checked only that New produces empty guidance. New scenario `acceptance/scenarios/95-new-file.ts` runs separate English and German fresh profiles: edit and save a BESTEST zone, record its kept identity, make a blank model, draw a different named zone using the existing fixture, capture the new identity, reload, and reopen each identity from Recent Documents to verify its own edit and absence of the other's marker. The runner discovers scenarios by filename. The new file passed the light Bun transpiler syntax check (run `20261227T045610728Z-20786-2idp1d`); no browser or full build was run. Because the active component build and UI have not been exercised, all new interaction, persistence and localization assertions remain unverified until the managed acceptance run; failure is a real sign-off gap, not an already demonstrated pass.


## Imported weather across a model edit

Scenario 05 now exports the model after importing the independently warmed custom EPW, checks that its JSON contains a weather-role link with target and pin, renames a zone, and verifies that edit after reload. It runs a new identified simulation against the independently calculated EPW mean and compares results with the original imported run. A second JSON export must contain the same exact weather link; after opening that file it checks the renamed zone and runs against the same weather again. This tests the same-profile linked-document workflow; it does not prove portable embedding across profiles.

The Energy JSON serializer is snapshot-based, the schema names the field `weatherLink`, and the EPW binder creates a head link with role `weather`. A light fixture check read 8,760 finite hourly records: Denver mean 10.8753424658 °C and warmed mean 15.8753424658 °C, a 5 °C difference (run `20261227T082423771Z-98481-0hei91`). The changed scenario passed Bun transpilation (`20261227T082351129Z-97186-u8m0qc`); no browser or full build was run. No rejection case was added because this flow does not establish a reliable user-visible refusal and retained-state contract for a malformed replacement. Execution and true weather persistence remain to be verified in the managed acceptance run.


## Refused personal EPW

The mounted simulation weather entry currently uses the linked `open-artifact-file` action, not the separate embedded-weather stream. Stdio EPW's natural codec sniffs a `LOCATION,` prefix and rejects fewer than eight header lines with `stdio.epw.header-lines`. The picked-file flow imports into a fresh owner and retires it on failure before the bound-file commit can keep it or dispatch the selected address. React displays a typed guest refusal when one is available, otherwise the localized file-open-failed notice.

The separate `acceptance/scenarios/05b-invalid-weather.ts` sets Denver, edits and saves a recognizable zone, captures the active kept-document identity and native JSON model/weather link, then picks the deterministic one-line `acceptance/fixtures/invalid-weather.epw`. It requires either the codec's exact refusal code or the English filename-specific file-open-failed message, and checks the same active document identity, selected Denver, edited zone, model and weather reference after refusal. It does not conflate an arbitrary failure or existing station text with the refusal.

The fixture was checked to be sniffable yet have one header (run `20261227T085743327Z-9562-mawaql`), and the actual scenario's refusal/source regular expressions passed five small checks (`20261227T085808120Z-10668-tgircv`). Bun transpilation passed (`20261227T085756899Z-10164-2meen1`). No browser or full build was run, so the end-to-end route and visible notice remain unverified. This test targets the linked React path and does not claim that the separate embedded-weather action is mounted.

## Findings, sizing and comfort hours

The findings and sizing scenarios now require a newly identified finalized simulation through the same acceptance helper as the results workflow. The findings case targets the actual windowed finding rows and requires Enter to change the selected entity IDs, including when a previous scenario already selected an entity. The sizing case reads the named results grid and checks separate design loads and simulated peaks in both locales. The comfort case requires the four authored heating/cooling setpoint-deviation and undelivered-load columns and integer hour counts bounded by the 8,760-hour run. An unrelated table, a zone name containing digits, or an earlier finalized run cannot satisfy these assertions. Both scenario modules and transitive imports loaded in `20261227T101708455Z-40060-j6q1xe`. Browser verification remains pending.
