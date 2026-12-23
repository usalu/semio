# Lane responses

`S` = `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.
Kept after the 21:40 split: Responses mode, the report module and its statistics, `discard-response`.

## Done
- Report module `S/🧬️schema/📨️response/📊️report/{🦀️.rs,🟦️.ts}` (`crate::schema::response::report`): `definition_columns`, `extend_columns`, `column_index`, `answer_text`, `iso_timestamp`, `readable_timestamp`, `ReportQuery`, `ReportBuilder::{new,advance,done,finish}`, `report`; TypeScript `reportSteps`, `responseReport`.
- Responses window `E/🎭️modes/📨️responses/🪟️windows/📊️results`: summary (count, labelled bars, average, median, range, latest texts), windowed table (8 question columns at a time), single response with previous and next; search, sort, direction; CSV, JSON and XLSX export buttons.
- Window state is one ephemeral transient (`🫧️transient`), changed by `showResponses {windowId, windowKindId, field, value, id}` (`E/🎮️commands/🔎️show-responses`), wired in enum, args bridge, manifest, retained commands, play app and the commands crate mirror.
- Above 20,000 response-by-question cells statistics fold 250 responses per retained step (progress, cancellation); the view shows "Calculate Statistics" until current ones are stored.
- Discard is a row action and a button, labelled undoable. Extension answers print as `name: value`.
- Fixed: positions kept for a large set could be read after the set became small.
- Handed over at the split: wide response export, `export-responses`, template JSON and TypeScript loader (see lane-templates.md and the exchange note).

## Ran
- `ts-tests.sh`: report 5 pass, JSON transport with response export 1 pass (22:05); templates 4 pass before handover.
- Rust: my `rust-check.sh` request was cancelled for finish mode. Window code and its tests are written, not compiled, not run.

## Open
- Compile and run the results window tests (mounted in the response events crate) and the submit lifecycle test.
- Browser: layout, input and select round trip, row activation, progress and cancel, transient size with 10,000 matched positions.
- The window logic exists in Rust only; language-neutral coverage is the report fixture and the change cases.
- Sort offers the first 31 questions only.
- A large set needs "Calculate Statistics" again after a discard or a new submission.
