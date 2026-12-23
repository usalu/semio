# Lane forms-journeys (browser acceptance)

**The suite has not run live.** Nothing was built, served or opened in a browser. `A` = `🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance`, `T` = this folder.

## Done
- `A/📋️forms-journeys/🟦️.ts`: 18 journeys in en-US and de-DE (36 tests, one journey is `fixme`). Picture per step; console, page, HTTP or input errors fail the step.
- Journeys 1–4 (build, answer, responses, back up/restore) use only controls found in the sources. Also written: templates, keyboard, three widths, axe light/dark, double submit, reload unfinished, closed, limit, two tabs, 2,000 questions.
- `🧰️driver` (selectors), `A/🧫️fixtures/📋️forms/🗺️journeys` (data + schema), `🧪️fixtures` (browserless check), `🎚️config`, `T/forms-journeys-run.ts`.
- One line in `🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts` (`testMatch`), so `test-e2e-forms` runs the suite.

## Ran
- Fixture check `repo tools exec --light bun -- test "./A/📋️forms-journeys/🧪️fixtures/🟦️.ts"`: 11 pass.
- TypeScript 7 (`node_modules/@typescript/typescript-darwin-arm64/lib/tsc -p T/forms-journeys-tsconfig.json`): no error in journey files, 85 in other files.
- `playwright test --list`: 36 tests; journeys 1–4: 8.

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

## Open
- Run live; selectors were read from source and never seen rendered.
- `fixme`: welcome page, minimum-length rule and duplicate have no control yet (inspector fields missing, builder sends `commands: None`).
- Two people = two tabs of one profile; that two Play tabs share a document is unverified; two users through a hub are not covered.
- Speed budgets (keystroke 200 ms, frame 100 ms) are chosen, not measured; the unwindowed builder may fail the 2,000-question journey.
- Whether `--light` admits a browser run under the memory warden is unknown.
