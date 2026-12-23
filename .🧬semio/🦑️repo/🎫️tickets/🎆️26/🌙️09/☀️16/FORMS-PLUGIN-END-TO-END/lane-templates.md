# Lane templates

`S` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Done (source)
- Seven bilingual templates in `S/🖼️assets/🧩️templates/*/🔣️.json`: contact, event-registration, customer-feedback, job-application, quiz, consent, custom-box. Together all 23 built-in kinds plus `flow` and `procedural3d`.
- Loaders `🧩️templates/🟦️.ts` and `🦀️.rs` (mounted as `templates` in the diff, editor and response-events crates). Shared answers: `🧩️templates/🧪️tests/🧫️fixtures/🔣️.json`.
- `set-active-example`: ids are the seven templates, `demo` and empty. `language` comes from the window locale (or the caller); no default. A form with questions is replaced only with `replace`; otherwise `forms.template.review` in the user's language.
- Catalogue section "Templates" (`E/📌️panels/🛍️catalogue/🧩️templates`): template, pages, questions, kinds; last row uses or replaces. On an empty form, activating the template row applies it.
- One undo step including description, welcome, thank-you and settings (`replace_design_operations` now emits `changeFormSetting`, which also fixes JSON import).
- Removed the unregistered `demo-session` example. Demo asset texts no longer say "Building Component"; "Fixture Slug" is "Preset"; the contributed kind is "Parametric Column" / "Parametrische Säule".
- Added the ten missing kind names and icons.

## Kept on purpose
`🖼️assets/📇️contact` and `🖼️assets/🌱️onboarding` are no longer offered anywhere. They remain only as codec fixtures, read by tests of other lanes in crates below the template loader.

## Edits in other lanes' files
`E/🎮️commands/🔣️set-spec-json` (command and tests), `E/🧵️retained-commands`, `E/📋️manifest`, `E/🕹️play-app`, `E/🧩️contributions`, `E/🗣️terminology`, snapshot text codec, `📖️playbook/🧩️extensions/🌀️procedural` (label, descriptor, actor fixture), old command tests, `T/ts-tests.sh`.

## For other lanes
- codecs-text: `S/🧬️schema/📝️definition/🔣️.json` lacks `description`, `welcome`, `thanks`, `settings`, `rules` and the other new fields. The Ajv oracle test of the templates fails until it has them.
- test-registration: register `🧩️templates/🧪️tests/🟦️.ts`.
- answering/viewer: whether welcome, thank-you, review and submit label are shown was not checked here.
- The catalogue preview and the navbar "Demo" pick were not tried in a browser.

## Ran
- `ts-tests.sh templates`: templates suite 5 pass, 1 fail (the Ajv definition oracle: outdated schema, above). Passing: kind coverage, both languages, model round-trip, submit and required-answer cases for all seven.
- `ts-tests.sh`: demo example suite 1 pass.
- Rust: not compiled, no Rust test ran. My check was queued, then Finish mode applied; round 2 of the shared loop had reported no result when I stopped. The template, command and catalogue tests are written and mounted.

## Open
- Compile and fix errors from the shared Rust loop, then run the tests.
- codecs-text: update the definition JSON schema, then rerun the templates suite.
- test-registration: register the templates suite.
- Browser: catalogue preview, replace and undo, both languages; navbar "Demo".
