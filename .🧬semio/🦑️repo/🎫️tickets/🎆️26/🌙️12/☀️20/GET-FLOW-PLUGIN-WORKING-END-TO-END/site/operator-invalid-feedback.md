# Flow graph input refusal feedback

A numeric operator input previously refused an invalid value by setting `aria-invalid`, but displayed no explanation and provided no accessible description. A person pressing Apply could see no reason the form remained open. The editor now renders the existing localized file-size error for file refusals and a new localized invalid-value alert for other refusals, associates it with the field by `aria-describedby`, and clears it when the value changes. The value is not committed on refusal; valid submission and existing controls keep their prior behavior. The English and German label entries are owned by `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts`; the NodeGraph owner supplies them to `🎛️operator-inputs/🖱️editors/🟦️.tsx`.

The schema-first neutral fixture `🎛️operator-inputs/🧫️fixtures/invalid.schema.json` / `invalid.cases.json` and focused `🧪️tests/invalid.test.tsx` cover English and German numeric refusal, no write, a visible alert and its independently computed accessible description, correction, and one valid write. The existing editor test’s label fixture was extended for the required new label. The ticket-only `operator-invalid-light.tsx` runs the real editor in jsdom, uses Ajv to validate the fixture, Testing Library user-event to drive it and `dom-accessibility-api` as the independent description oracle; it also checks the actual locale catalog.

Red before production edits: `20261229T214014860Z-55808-6f650m` failed because the invalid value had no explanation. Green after edits: `20261229T214152487Z-74620-byrhm6` passed both locales. Reproduce from workspace root with `repo tools exec --light bun -- <ticket-site>/operator-invalid-light.tsx`. This is real React/jsdom interaction, not a browser or assistive-technology run. The ordinary full Vitest suite and TypeScript build were not run while the compiler is active; actual candidate/browser and screen-reader validation remain pending. No runtime library was added.

SHA-256 at the test run (paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/` unless stated):

- `🟦️.tsx`: `54d31fecab67e11c69127cb2c951d7d3350ffb3120b6845b21065dbd1aa9f322`
- `🎛️operator-inputs/🖱️editors/🟦️.tsx`: `60b751504d8b797d18be5bc9240e17d3843daa23c072550a27a13db8d07a6980`
- `🎛️operator-inputs/🧪️tests/🟦️.test.tsx`: `c86689445520bb5373e4c0270fd9c52bb2b0502a3353f770e24001aba34c5dbf`
- `🎛️operator-inputs/🧪️tests/invalid.test.tsx`: `63379a7081c4c7c5ecbe597e529d020d52493089c6323d2237cc7e259fc0730c`
- `🎛️operator-inputs/🧫️fixtures/invalid.schema.json`: `6682e1c1435166cb3c4315b4b83adc1e21f3c288cce689527a2bdb0a18db0556`
- `🎛️operator-inputs/🧫️fixtures/invalid.cases.json`: `777d7127fc1aa43c2c1f18ba098a00a3c2f7b2200f6d8025ec7d376db47f65d7`
- `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts`: `ef260e3607333acf0572cc162827097e5568b263805abb5dd260d624c6506fcb`

## Managed-entry and blur follow-up

The managed `repo test-file` entry was requested for `invalid.test.tsx` and the existing operator-input test together (`20261229T214340399Z-92754-qteabo`). It remained queued for 63 seconds for its 768 MB admission, behind earlier work, and was cancelled without starting the test, provisioning or a build. No managed Vitest pass is claimed.

The focused real React/jsdom harness was extended to move focus from Apply to Reset after a refusal and confirm that the alert and independently computed accessible description survive blur. On returning to the field and correcting the value, it checks that `aria-invalid`, the alert, `aria-describedby`, and accessible description all clear, and that applying the valid value performs exactly one write. This passed for both languages (`20261229T214515981Z-11367-4hzn72`). The renderer-owned focused test has the same new assertions; it remains to be run through managed Vitest when admitted.

The longest of the newly added source/test fixture paths is 158 Unicode characters / 211 UTF-8 bytes from the absolute workspace path; the focused test path is 152 characters / 205 bytes. No compiler or browser was started.

Updated `🎛️operator-inputs/🧪️tests/invalid.test.tsx` SHA-256: `1da91345a7c420d0925e08d06bd19df8c0be5b3f9bebe577235d5a101b7d0e90`.

## Focused managed Vitest result

The repository-managed lightweight Vitest entry subsequently ran the actual focused test and neighboring existing suite together: **2 files, 30 tests passed**, including the new blur/correction lifecycle (`20261229T214726028Z-35903-epzpgf`). This supersedes the earlier pending Vitest status. Command from the workspace root:

```text
repo tools exec --light vitest -- run --root "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️operator-inputs" --maxWorkers=1 --no-cache invalid.test.tsx 🟦️.test.tsx
```

The run used jsdom and did not launch a browser or compiler. The previously noted actual browser and screen-reader validation remains pending.

## Bounded actual Chrome check

`site/operator-invalid.browser.test.ts` bundles the real production `OperatorInputEditors` and real localized catalog, compiles the owner’s Tailwind classes, and serves the isolated component locally. In installed Chrome, one bounded test passed both English and German keyboard scenarios: Tab to the input trigger, Enter, type an invalid numeric value and Enter; the error has nonzero visible bounds, the input is invalid, and an independent `dom-accessibility-api` computation resolves its associated localized description. The invalid submission makes no write; after Tab/blur the visible description persists, and correcting the input clears the message and description, commits exactly one valid value and returns focus to the trigger. Page and request errors were checked; browser and loopback server closed in `finally`. Run `20261229T215043766Z-73868-9o9wif`: **1 pass, 34 assertions**.

Reproduce from the workspace root with `SEMIO_FLOW_TEST_BROWSER_CHANNEL=chrome repo tools exec --light bun -- test ./<ticket>/site/operator-invalid.browser.test.ts`. An initial invocation without the `./` path prefix was refused by the Repo Bun path guard before running any test or launching a browser (`20261229T215035051Z-72116-98wvgi`). The successful run used the prefixed path.

This isolated browser witness exercises the real component, catalog and compiled owner utility classes, but not the full Flow candidate, application evaluation, complete production stylesheet/theme, localization selection, screen reader or OS-level accessibility tree. No candidate promotion or broader browser result is asserted.

Browser test SHA-256: `65e462d563da06190645f26a491b4fa89c910c0fe179d01333b3eb0e99760577`.

## Installed WebKit observation

Playwright WebKit 2370 was used from the existing repository browser cache; no browser provisioning or compiler was started. With native settings unchanged, the strict plain-Tab run failed at the operator trigger (`20261229T220115485Z-85358-i87xt1`). The operator trigger was confirmed visible before that Tab. This is a real focus-traversal observation in this host/browser configuration, not proof of its OS preference or of a full candidate failure.

A separately reported continuation preserved the native browser settings and tried Option+Tab when plain Tab skipped that button. That route completed the isolated test: **1 pass, 34 assertions** (`20261229T220205482Z-93876-7s1o5w`). It does not erase the strict plain-Tab failure. The harness defaults to its prior Chromium behavior; `SEMIO_FLOW_TEST_BROWSER_ENGINE=webkit` selects this optional observation and logs the fallback. No product source changed. These isolated desktop WebKit runs do not establish mobile, actual Safari settings, screen-reader behavior or full-candidate acceptance. Browser and server closed after each run.

Reproduce with `PLAYWRIGHT_BROWSERS_PATH=<repository>/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright SEMIO_FLOW_TEST_BROWSER_ENGINE=webkit repo tools exec --light bun -- test ./<ticket>/site/operator-invalid.browser.test.ts`. Current modified harness SHA-256: `3049fd1367b75940d6bf922f003ab238b1e3b56039a99c4dac1a516ecf165956`.
