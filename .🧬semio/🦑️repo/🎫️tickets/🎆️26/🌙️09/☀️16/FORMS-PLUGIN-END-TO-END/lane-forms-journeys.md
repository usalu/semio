# Lane forms-journeys (browser acceptance)

## Live round 1 (25 December, stopped for the Rust round; findings in `T/live-findings.md`)
Older sentences below that say nothing ran live are superseded.
- Passed (en-US): smoke (with `FORMS_JOURNEY_SETTLE_MS=2000`), welcome/minimum length/duplicate, back up/restore/reload, load every template. Answer-with-skipped-page ran to the end with one soft failure (F4).
- Red for product reasons: build from nothing at "survives reload" (F0, profile was a copied one then), read/search (F5), keyboard answering (F6).
- Failed for a test reason now fixed, not rerun: build (collapsed option and rule rows), phone 390 (mode buttons are not in the phone navbar).
- Not run: the other journeys, all of de-DE.
- Selectors corrected: builder `data-surface-id="window:forms-blueprint"`; no `data-layered-pane` on the standalone site (body); side panels float over the windows and are closed after use; notices are dismissed and annotated (`[data-semio-transient-notice]`); collapsed inspector groups are expanded with ArrowRight; radios are matched by text; results views switch by keyboard; long builders need a 2600 px high viewport (rows are windowed); `TEMPORARY_KNOWN_ISSUES` in the driver.
- Updated by reading for the next build: `workshop` template, demo with 10 responses (counts are relative), "Fill Form" button in empty Responses, `FORMS_JOURNEY_SETTLE_MS` default 0. A fresh context per case (first visit about 30 s until the `setActiveExample` bug is fixed); no reused profile, because a return visit loses data (F0).
- Run: `sh T/forms-journeys-live.sh '<grep>' <port>`; log in `T/🗑️generated/live.log`.


**The suite has not run live.** Nothing was built, served or opened in a browser. `A` = `🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance`, `T` = this folder.

## Done
- `A/📋️forms-journeys/🟦️.ts`: 31 journeys in en-US and de-DE (62 tests, no `fixme`). Picture per step; console, page, HTTP or input errors fail the step.
- Added 24 December (features written that day): welcome page, minimum length, duplicate (former `fixme`); piped title; calculated question; scored quiz; per-form theme with contrast; copy link into a fresh context with prefill; answer file imported twice; keyboard copy/cut/paste/duplicate/delete/reorder with undo; page condition authored and branched; response charts and every kind's readable answer; signature by pointer and keyboard; 320 and 375 px with 44 px targets; own origin only and reload.
- `A/📋️forms-journeys/💨️smoke/🟦️.ts`: 60 s limit, two questions, answer, submit, see the response, prints console errors. Not in `test-e2e-forms` (its `testMatch` names the main file only).
- `🧰️driver` (selectors), `A/🧫️fixtures/📋️forms/🗺️journeys` (data in `features`, `calculated` added, `assumed` removed), `🧪️fixtures` (browserless check of the new data against the TS twins), `T/forms-journeys-tsconfig.json` (smoke added).

## Ran
- Fixture check `repo tools exec --light bun -- test "./A/📋️forms-journeys/🧪️fixtures/🟦️.ts"`: 17 pass.
- TypeScript 7 with `T/forms-journeys-tsconfig.json`: no error in journey files, 26 in other files.
- `playwright test --list` through `T/forms-journeys-run.ts`: 64 tests in 2 files. Nothing ran in a browser.

## Run (commands read from source, not run)
Needs first: Rust green (see `live-run-path.md`), then:
```bash
repo run workspace:components -- describe forms --profile prototype
```
In `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry`:
```bash
repo ./📜️script.ts generate
```
In `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript`, port 6058:
```bash
repo ./📜️script.ts dev playground forms react prototype
```
Journeys 1–4, from the repository root (once: `repo run workspace:deps-browsers`):
```bash
FORMS_JOURNEY_PATH='/?plugin=forms' repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/forms-journeys-run.ts" http://127.0.0.1:6058 --grep "build a form|answer a form with a skipped|read, search|back up, start"
```
Drop `--grep` for all. Pictures: `T/🗑️generated/forms-journeys/run`. Alternative that builds and serves itself (all journeys): `repo run @semio-tech/semio-tech-play:test-e2e-forms`.
Use the runner: root `node_modules/playwright/cli.js` loads a second Playwright copy and fails with `did not expect test.describe()`.

## Exported site (plain static server)
Serve the exported `play` folder with any static server, then from the repository root (`FORMS_JOURNEY_PATH=/` for the single-app Forms site; leave it unset for a grid build, which opens `./#forms`):
```bash
FORMS_JOURNEY_PATH=/ repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/forms-journeys-run.ts" http://127.0.0.1:<port> smoke
```
Drop `smoke` for every journey. Clipboard journeys need `localhost`, `127.0.0.1` or https.

## Product notes (from source, not seen live)
- A copied link drops the query (`launch-link/🟦️.ts` `writeLaunchLink`), so a host that selects the app by `?plugin=forms` loses it; the link journeys may fail there.
- The results view reads a signed answer as "Signature"/"Unterschrift" (`report_words` passes `labels.signature`), the review page as "Signed"/"Unterschrieben".
- Escape in the builder clears only the host's own selection (`BlockListHost` `clear` sends nothing), so the inspector keeps the question and offers no way back to the form settings by keyboard.

## Open
- Run live; selectors were read from source and never seen rendered.
- Assumed without a source proof: framework Cmd/Ctrl+C, X, V over the builder selection; import of an answer file applies without a preview step.
- Two people = two tabs of one profile; two users through a hub are not covered.
- Speed budgets (keystroke 200 ms, frame 100 ms) are chosen, not measured.
- Whether `--light` admits a browser run under the memory warden is unknown.
