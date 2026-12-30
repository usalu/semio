# Canonical Remodel shell coverage priorities

The release verifier enumerates Chromium and WebKit checks for Examples, menus, screen widths, reopen, samples, media, storage, two-tab recovery, video and reconstruction. That list describes intended gates, not evidence that they passed for this POC. The POC proof and `design-sources-ui/overview/report.json` show Chrome passed Demo Session → No example at 1440 and 1280 English and 390 German, and model orbit/zoom. The live POC manifest on port 57730 declares core SHA-256 `edbddf0e81285d41cbae052e3880a3e1cdafe4e1ab81b9577676c258db98b6ea` (97,064,863 bytes), the previously optimized core, not the fresh native release core.

1. **Catalog media switching.** Run the existing `shell-canonical-examples-catalog` Playwright journey on the POC. It verifies Synthetic Orbit actually exposes 36 photos and switching to Demo restores the empty media state, with committed selection and no refusal. The release script includes it, but the POC overview report does not. The journey bounds selection/opening at 180 seconds and media at 60 seconds; retain per-step timings and failures.
2. **Routine local documents.** Run `shell-autosave,shell-documents`: three photos save and return after reload, then New, Reopen last and Forget saved copy. The release verifier now includes these steps as a separate document group. A separate Chromium regression report passed them in 9.18 and 21.61 seconds on the same historical core, so they are not wholly untested; rerun against the exact release candidate, and record bounded elapsed times rather than treating historical evidence as release proof.
3. **Browser and persistence coverage.** The current verifier includes WebKit canonical Examples, both two-tab cases, and three reopen cases; run these on the exact candidate before release and record timings, especially the 60-second reopen bound. The previous historical Chromium finished-model report took 45.6 seconds to reload and 44.8 seconds from the list, leaving limited headroom. Firefox is optional in the script and should be reported as such, not inferred from Chromium/WebKit.

The first two checks run against the served packed POC without native capacity, with the existing Playwright reservation and journey timeouts. They are exploratory evidence for that historical core. For release evidence, explicitly compare the journey report core SHA-256 to the independently expected fresh optimized native core and require the complete asset audit and browser verification marker for that same candidate. A mismatch or unavailable fresh digest blocks a latest-core claim. No new browser run, source change, or native build was performed in this review.

## POC Chromium checks, 2026-12-27

Three existing journeys ran sequentially against `http://127.0.0.1:57730/`, each with a separate ticket-generated output. All reports identify core `edbddf0e81285d41cbae052e3880a3e1cdafe4e1ab81b9577676c258db98b6ea` and contain zero console entries:

- `shell-canonical-examples-catalog`: passed in 14.161 seconds, including Orbit’s 36-photo media and Demo’s empty state.
- `shell-autosave`: passed in 9.488 seconds, including saving and reloading three photos.
- `shell-documents`: passed in 22.852 seconds, including New, Reopen last and Forget saved copy.

The initial catalog attempt was interrupted by the reviewer during startup; the separately recorded retry passed. These checks cover the historical-core POC only. The fresh-core digest and full release suite remain required for release evidence.

## Fresh reconstruction persistence gate

The production Chromium reconstruction group now reopens Remodel on the same origin after importing, reconstructing, finalizing, saving, and exporting the 36-photo run. It uses the existing opening-cover and document-evidence checks to compare all 36 photos and all five Results rows against the actual just-saved reconstruction. A saved status by itself cannot pass this check. The registered journey list and release script syntax passed; the fresh browser run awaits the release component.
