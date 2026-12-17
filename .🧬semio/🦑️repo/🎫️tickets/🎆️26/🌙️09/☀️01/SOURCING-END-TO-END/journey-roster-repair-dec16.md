# Journey Roster Repair — 16 December

The strict journey roster required `combined Pool filters intersect and reset` once per locale, but the authored core script omitted it. The restored step checks the independently documented 200 query rows, Beams / Solid Timber / minimum 25 intersection, conflicting Steel and Slabs combinations, and complete reset. The empty-table placeholder is excluded from data rows, and pressed-state waits prevent racing the filter updates.

The prior 34-step core verdict was rejected by the strict validator. An independent SQLite ordered-roster comparison now finds 18 authored core steps per locale; the unchanged validator accepts 36 explicitly synthetic rows. A focused real browser run passed the restored step in English and German (`combined-filter-verified-dec16/combined-filter-focused.json`, run `20261216T003553055Z-98780-naigmo`). A complete new 36-step bilingual verdict has not yet been run.

The five additional missing entries are absent from both HEAD and index versions of their journey files and from ticket scripts/reports outside generated output. The editing lasso and Restock cancellation remain for follow-up. Viewer Copy and history retarget coverage are being restored against the existing product contract; their browser verdicts are pending. The existing viewer empty-selection and system-clipboard assertions are retained.

## Additional checks

The added history retarget check passed in English (`20261216T003954210Z-33057-dc9p4z`): overwrite retargeted the KVH mutation to IPE and reopening showed the new reference. German has not been run. Ordered source entries now match history 31/31 and surfaces 42/42; editing and operations each have one still-missing entry.

The first Viewer Copy probe failed on its old Actions-pane locator. The viewer framework publishes Copy as a keyboard command, so the step now exercises the shortcut while retaining the no-selection, clipboard and document checks; its new verdict is pending. The initial Grid keyboard probe also failed at a bad locator rather than a key assertion; the corrected host selection requires a new run. Neither failure proves a product regression.

The Viewer shortcut rerun verified the empty-selection sentinel and then showed selected Copy writes the expected `sourcing.clipboard.v1` payload for Glulam with count 2. The selected-copy test now asserts that payload; it retains the unchanged-system-clipboard assertion for empty Copy. A full selected-copy-to-paste verdict remains pending. The initial focused runs also exposed test-only issues: the old Actions-pane locator and diagnostic debug traces; both were corrected without treating them as product failures.

The corrected Grid keyboard route was tested in English (`20261216T004457047Z-88231-fv60a7`): pointer selection succeeded and Escape cleared it, but Home then Enter on the focused `window:sourcing-grid` surface left the selection empty for 20 seconds. This is a behavioral failure and is being investigated in the shared World3d host.

The shared React keyboard repair subsequently passed the focused English Grid journey (`20261216T004747343Z-40981-hmtyqm`): pointer selection, two distinct keyboard selections, and Preview update. The Viewer Copy focused English journey also passed (`20261216T004631571Z-17516-ggecsi`), including unchanged clipboard for an empty selection and an exact selected count payload followed by Editor paste. Full bilingual suite verdicts remain outstanding.

The old Actions-pane check expected clipboard commands that have moved to framework commands; the screenshot instead shows the Grid-display and selection actions. The journey now asserts those actual window actions while the Viewer and editing journeys cover clipboard behavior. The Restock localization failure had a palette modal open, so the role-based Pool lookup was inaccessible; the check now uses the shared dismissal helper. Bilingual isolated checks are in progress.

The isolated bilingual Actions-pane, Command-panel and History-panel check passed after correcting the current `setInteractionGranularity` ID (`20261216T005130505Z-97222-wqg36r`). In the same run Restock reached the localized palette in both languages, but Escape left the focused search input visible for five seconds. The remaining descriptions are blocked by that modal; the palette owner is investigating.

The requested combined bilingual run passed Actions and responsive layout, but command palette Escape failed; the modal then blocked Restock, dialog and split checks (`20261216T005322163Z-12653-rp53kq`). The focused Escape probe showed all three attempts, with and without a query, remained open while the input was focused. Its event trace identifies `window-pane-exclusivity/🟦️.ts:66–67` document capture as preventing and stopping Escape (`🗑️generated/palette-escape-dec16/palette-escape-probe.json`). The framework owner is handling the repair.

After the shared modal Escape repair, the real focused trace passed all three trials (populated, empty, populated; `20261216T010031985Z-74122-yhie9z`). The combined bilingual Actions, palette, Restock, dialog, layout and split journey is running against the repaired host.

The combined focused browser rerun after modal repair passed all 12 checks: Actions, palette find/run, localized Restock and descriptions, keyboard dialogs, responsive layout and split resizing in English and German (`20261216T010056448Z-78195-2cj6vq`, `🗑️generated/surfaces-focused-after-dec16/surfaces.json`). There were no residual failures in these focused steps.

## Strict bilingual core verdict

The full live core journey passed all 36 observed steps, 18 per locale, under a 768 MB capacity grant (`20261216T010348218Z-3737-2giuet`). The independent strict verdict validator accepted the actual `🗑️generated/core-strict-dec16/journey.json` (`20261216T010700434Z-57726-e0ykgs`). Both captured console fault files are empty.

The managed Vite log recorded HMR updates to ShellHost and operation-settle at 02:06:39 and 02:06:53 local time, during the last German steps; no full reload was logged in that interval. Both affected steps passed, including folder save, reload and reconnect. This is the observed live-source result with those updates, not an immutable source-cut proof.

## Full strict surfaces attempt

The full bilingual run observed 82/84 passing (`20261216T010759385Z-65385-2mvl2z`); the strict validator correctly rejected its actual verdict (`20261216T011635919Z-18006-jowhjy`). Both failures were the keyboard Grid step’s initial clear-selection precondition, before any navigation key. The preceding full-sequence step armed Select; the existing editing journey specifies first Escape disarms the tool and a second focused Escape clears its selection. The keyboard step has been corrected to follow that contract; a focused bilingual three-step replay is queued.

Each locale also logged two `original-turn.semantic UnsupportedOwner` errors at plugin close, although the current verdict policy did not fail those steps. This separate lifecycle issue was reported for investigation; the 82/84 result is not a clean strict pass.

The first corrective replay still failed the clear-selection precondition after two Escapes in both locales (`20261216T011641730Z-19082-inevu0`); the earlier two-Escape assumption was insufficient in this sequence. The dedicated keyboard test now uses the explicit Curated Clear Selection action as setup, then asserts an empty selection before exercising keyboard navigation. Escape behavior remains covered separately. A clean replay remains pending.

The explicit Clear Selection setup passed the exact three-step Grid sequence in both locales, 6/6 (`20261216T012154371Z-16801-i7sj5u`). Vite’s last relevant HMR preceded capacity admission; no full reload was logged during the replay. The full strict surfaces attempt remains 82/84 and must be rerun to produce a strict all-pass artifact; the separate plugin-close errors remain under investigation.

## Full strict surfaces rerun

After correcting the Grid setup, the full live bilingual surfaces journey passed 84/84 observed steps under a 768 MB capacity grant (`20261216T012408458Z-60420-t9b89n`). The unchanged strict roster validator accepted the actual verdict (`20261216T013405610Z-37013-cpz8ft`). Browser capacity was released at completion before the coordinated host changes.

Both console captures still contain two `original-turn.semantic UnsupportedOwner` plugin-close errors each. The current verdict validator does not reject those errors, so this is a passing roster and behavior verdict with a separate unresolved lifecycle finding, not a clean-console proof.
