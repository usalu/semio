# Forms to production: contract and lanes (2026-12-23)

Binding for every agent and child session on this ticket. Paths: `S` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`, `PB` = `🧰️framework/🛍️products/💻️os/🔨️modules/📖️playbook/🗿️artifacts/📖️playbook`, `T` = this folder.
Source: three read-only audits of 2026-12-23 (authoring, answering, UI elements). They read code; nothing in them was run.

## Confirmed faults to remove
1. Defaults are stored as answers: an untouched single, number, slider, boolean or colour question is submitted as if chosen, so `required` never fires.
2. Try accepts at most 64 answers and 16,384 bytes per answer; longer forms cannot be finished.
3. Required errors show before the user touches anything; Next and Submit are disabled or refuse without a reason.
4. Export writes `.forms` text, import reads JSON only: no backup and restore.
5. The viewer ignores conditions, kinds and labels. Responses show raw option values and raw JSON.
6. A question added from the catalogue lands on the first step, not the selected one. Step reorder has no control. Nothing can be duplicated, copied, pasted or deleted by keyboard.
7. `setTryValues` and `resetTry` have dead non-retained handles; several commands do nothing silently on bad input.
8. CSV cells that start with `=`, `+`, `-`, `@`, tab or CR are not neutralised.
9. Layout titles "Try", "Fill Form" and "Responses" are English only; kind options in the palette show raw ids.

## Model contract (field names are the JSON names; Rust uses snake_case)
`PlaybookBlock` (`FormQuestion`) gains optional:
- `rules`: `{ minLength, maxLength, pattern, minSelected, maxSelected, earliest, latest, message }`. Lengths count Unicode scalar values. `earliest`/`latest` are ISO strings of the question's own kind. `message` replaces the built-in error text except for `required`.
- `appearance`: string. single: `menu` (default), `list`, `buttons`, `images`. multi: `list` (default), `buttons`, `images`. rating: `star` (default), `heart`, `number`.
- `allowOther`: bool, single and multi only.
- `rows`: option list, matrix only.
- `alt`: string, image only.
`PlaybookBlockOption` gains optional `src` (image choice). `PlaybookStep` gains optional `condition` (page shown only when true: this is branching).
`PlaybookExpr` gains `not {expr}`, `greater {left,right}`, `less {left,right}`, `contains {left,right}` (array membership or substring). Numbers compare as numbers, ISO strings as strings, anything else is false.
`FormsDefinition` gains optional `description`, `welcome {title, text, button}`, `thanks {title, text}`, `settings {submitLabel, showProgress, review, closed, responseLimit}`.

New kinds and answer values:
| kind | answer | notes |
|---|---|---|
| email, url, phone | string | own format check, no network |
| time | `HH:MM` | |
| dateTime | `YYYY-MM-DDTHH:MM` | local, no zone |
| rating | integer 1..max | `max` default 5, at most 10 |
| scale | integer min..max | default 0..10; end labels in `options[0]`, `options[last]` |
| ranking | array, permutation of all option values | |
| matrix | object row value to option value | required means every row |
| signature | `{ width, height, strokes: [[x,y,...],...] }` | integers |
An "other" answer is `{ "other": "text" }` in place of the option value.
A file answer is `{ name, mediaType, size, content }` with `content` bytes, bounded; the bound is shown to the user.

Answers: a question without explicit `default` starts unanswered (`Null`). Forms owns `initial_answer`; `default_value_for_block` stays for flow and procedural parameter presets and must not be used by forms answering.
Error codes: `required type range step option date color vector format tooShort tooLong pattern tooFew tooMany tooEarly tooLate ranking matrix signature file`. An error carries its bound: `{ questionId, code, bound? }`.
`pattern` runs on an owned, linear-time matcher with a documented subset, same in Rust and TypeScript, tested against the platform RegExp.
A hidden step or question is never validated and never submitted.

New mutations, each with an inverse and conflict targets like its neighbours: `change-step-condition`, `change-form-setting` (one field per event, covering description, welcome, thanks, settings). Duplicate and paste reuse `create-block` / `create-step`; option reorder and bulk paste reuse `change-block-field` on `options`.

## Lanes and ownership
| Lane | Owns |
|---|---|
| model | `PB`, `S/🧬️schema`, `S/🚪️io` codecs (binary, text, sqlite, diff, mutations), their TS, JSON Schema, GraphQL, proto, SQL and fixtures |
| inputs | framework UI contract and renderers: input kinds email, url, tel, time, dateTime; `maxLength`; the file input's path to the plugin |
| answering | `E/🎭️modes/📝️blueprint/🪟️windows/▶️try`, `E/🎭️modes/✍️fill`, `S/👁️viewer`, commands set-try-value(s), set-try-value-step, next-step, previous-step, reset-try, submit |
| authoring | `E/📌️panels`, `E/🎭️modes/📝️blueprint/🪟️windows/🧱️builder`, `E/❓️questions`, every authoring command, manifest, command enum, retained routing, args bridge |
| responses | `E/🎭️modes/📨️responses`, export-responses, discard-response, export-snapshot, set-spec-json, set-active-example, `S/🚪️io/📥️import`, `S/🚪️io/📤️export`, response export, `S/🖼️assets`, `S/📚️examples` |
| verification | coordinator: Rust check and tests, component build, serve, browser journeys |

A lane that needs a line in another lane's file adds just that line, reading the file immediately before. `E/🗣️terminology` is shared: each lane adds its own labels, English and German.

## Rules
- Obey the repo's `CLAUDE.md`: no git command that changes anything, no worktrees, no `AGENTS.md` edits, no comments inside definitions, no compatibility layers, no new runtime dependencies.
- Test first, with language-neutral fixtures used by Rust and TypeScript and an independent oracle (Ajv, fast-json-patch, csv, platform RegExp).
- Work per keystroke and per render must scale with the visible step, not with the form or the response count.
- Memory is 16 GiB and Cargo is queued. Use `T/rust-check.sh` and `T/ts-tests.sh` once they exist. Only the verification lane builds components, serves or opens a browser. Never kill or restart a process you did not start. Never bypass admission.
- A denied action stays denied: report it, do not reach it another way.
- Report what ran and what did not. "Written, not compiled" is a valid state. Notes go to `T/lane-<name>.md`, logs to `T/🗑️generated/`.

## Additions from the import, extension and test audit
Read from source, not run; verify before changing.
- model: new kinds must join `PLAYBOOK_BUILTIN_KINDS`, or they are treated as extensions. Rust and TypeScript differ on a bad `condition` (code against thrown error) and on `params`; align them. `forms-1-mutate` still owes a third-party oracle. `🧪️tests/🌵️mutate-forms-1` and the editor-config twin are unregistered Rust tests: register them.
- model: the TypeScript `test` target names three suites explicitly; about 19 others may not run. Confirm, then make every forms suite run.
- authoring: `📌️panels/🔍️inspection/🦀️.rs` unwraps `model.ids[0]` and a find: a stale selection could panic. An extension contribution that fails to decode is dropped without a diagnostic (`S/🧩️extensions/🦀️.rs`, `E/🧩️contributions`); show one. The authoring lane owns both folders.
- answering: `set-try-value` has several `Mutex.lock().expect` and `buffers.remove(..).expect` in production paths; return faults instead.
- responses: `S/🚪️io/🟦️.ts` lists CSV and XLSX import that Rust does not have and calls ZIP lossy where Rust says exact. The XLSX test takes its expected grid from the function under test. JSON export and `export-snapshot` have no test. `flow` and `procedural3d` have no example, and `demo-session` is not registered.

## Fleet split, 21:40 (more agents, separate files)
Each row takes its files out of the original lane. If the original owner has already written part of a row, that part stays as it is and the new agent completes and tests it. Read a file right before editing it.
| Agent | Takes over | From |
|---|---|---|
| codecs-physical | `S/🚪️io/💾️binary`, `S/🚪️io/🪶️sqlite`, `S/🚪️io/🗜️archive-codecs` | model |
| codecs-text | `S/🚪️io/📝️text` (except `📨️response/📤️export`), and every `.graphql`, `.proto` and JSON Schema under `S/🧬️schema` | model |
| test-registration | forms `📋️project.json`, `📜️script.ts`, `🔮️oracles`, `S/🧪️tests/🌵️mutate-forms-1`, the editor-config twin | model |
| viewer | `S/👁️viewer` | answering |
| signature | a reusable ink signature control in the framework plus its use in Try | answering |
| conditions | `E/📌️panels/🔍️inspection/🫥️visibility`, `E/❓️questions` condition editing | authoring |
| block-list | the framework block-list host: inline title editing, keyboard move, multi-select, empty state | authoring |
| exchange | `S/🚪️io/📤️export`, `S/🚪️io/📥️import`, `S/🚪️io/🟦️.ts`, response export, export-snapshot, export-responses, set-spec-json | responses |
| templates | `S/🖼️assets`, `S/📚️examples`, `E/📚️examples`, set-active-example | responses |
| forms-extensions (session) | `✏️s/🔌️plugins/📖️playbook/🧩️extensions`, `S/🧩️extensions`, `E/🧩️contributions` | authoring |
| forms-scale (session) | large-form and many-response fixtures, work-bound laws, hot-path fixes agreed with the file's owner | new |
| forms-journeys (session) | `🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance` forms journeys and their fixtures | new |
Notes of each go to `T/lane-<agent>.md`.

## Rust checks (21:50)
One loop, run by the coordinator, compiles the whole Forms workspace for everybody. Call `rust-check.sh [<path or crate text>]` in the background after a finished piece of work: it waits for a round that starts after your call and prints the errors, filtered if you give a text. Never call `rust-run.sh` or `repo cargo` yourself. A round can wait a long time in the memory queue; keep writing meanwhile. Fix errors in your own files and tell the owner of a foreign file through your note. If no round has come back when your work is written, finish with "written, not compiled": the coordinator takes it from there.

## Multi-user faults (audit read at 21:36, not run)
Verify each in the current source, write the failing fixture first, then fix.
1. **model:** `closed` and `responseLimit` are checked only in the UI. `commit-response` must refuse with `mutation.closed` and `mutation.limit` in its diff. Restoring a discarded response (the inverse of `discard-response`) must still work on a closed or full form, so the two cases need to be told apart in the event.
2. **answering:** a second Submit before the first commit is visible creates a second response. A set `submittedResponseId` means "in flight": block until it is resolved, and offer a retry that reuses the same id.
3. **model:** an inverse restores the old value even if somebody else changed it since. First check how the framework's history undo handles a changed head and how xlsx does it; then carry the expected value and refuse with a visible message instead of overwriting.
4. **model, authoring:** `reorder-step` and `move-block-to-step` address absolute positions, so a concurrent insert puts the item in the wrong place. Address by neighbour id.
5. **model, answering:** answers are validated against the current definition, not the one the respondent saw. An answer whose question was deleted disappears silently. Tell the respondent what changed before submitting.
6. **answering:** unfinished answers are lost on reload while the page number survives. Keep them in persisted local state, cleared after submit or reset. File contents may be left out if the user is told.
7. **answering:** another person's commit may invalidate a long text while it is being typed (`checkpoint-invalid`). Prove with a test whether it does; if so, continue against the new revision.
8. **authoring:** two authors on the same field: the last write wins silently. Show that the value changed elsewhere before overwriting it.
9. **authoring:** neither editor nor viewer shows other people. Use the presence the framework offers, as flow does with its peer overlay.

## Open work-bound violations (from forms-scale, 21:48)
- block-list, authoring: every render of the builder sends every page and question. The block-list contract needs a window (visible range plus totals), and the builder must fill only that.
- answering: Submit runs in one turn; it needs chunks, progress and cancellation.
- exchange: import has not been looked at for bounded work.
- coordinator: copying the whole snapshot on apply and decoding everything on open are framework-level.
The Rust loop only checks for now. Tests run after the first green round.
- From round 2 the Rust loop checks all crates of the Forms workspace with their tests, then the procedural question provider. Round 1 covers one crate only.
- Failing TypeScript, found by forms-extensions: the `change-block-field` fast-check oracle (counterexample `appearance: null`) belongs to model; `Cannot find module '@semio-tech/forms-js'` in the consumers suite belongs to test-registration; `📊️results` still prints extension answers as JSON (use `report::answer_text`) belongs to responses.

## Rust round 1 (22:03)
Compiled nothing: a `Cargo.toml` of the workspace had changed without its lock. If you change a dependency, refresh the lock in the same step: `repo cargo --store=shared --configuration=prototype --language=en -- update --workspace --offline --manifest-path <workspace>/Cargo.toml`.

## Accessibility (audit 22:04, source only, no browser)
- answering: respondents get the native text field and text area for text, long text and "other", not the code-editor surface. The editor surface swallows spell check, dictation and autofill, and Tab inserts a tab. Keep it for code and formulas.
- answering, inputs: after a refused Next or Submit, and after a page change, focus must move to the first problem or the new page title. Check whether a plugin can request focus; if not, build it into the UI contract.
- a11y agent: Field, Input, Textarea, Stepper, Slider, Radio, Checkbox and Label primitives under `🧰️framework/🔨️modules/🖱️ui/🧱️elements`, the contrast checker, autofill tokens, 24 px targets, focus outline, wrapping at 200 % zoom.

## Finish mode (22:12), overrides everything above
The account's weekly budget is the limit now. 16 agents used 8 % in seven minutes.
1. Finish only the piece you are in the middle of. Start no new item, no new helper agent.
2. Leave every file complete and compilable: no half-written module, no call to something that does not exist, every new file wired in. Rather leave a feature out than half in.
3. Do not wait for a Rust round and do not poll. The coordinator compiles and sends errors.
4. Write in `lane-<name>.md`, at most 40 lines: done, what ran with its result, and "Open" with one line per item left.
5. Then end your turn with a report of at most 10 lines.
Order from here: compile, tests, live in the browser, journeys. Open features follow one at a time after that.
