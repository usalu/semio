# Lane viewer (`S/👁️viewer`)

State: written; TypeScript run; Rust written, not compiled.

## Done
- The window shows the real form read-only: title, description, welcome, one page (or part of a page) at a time, every kind through `✍️answering/🖼️render` with `bind: None`, notes, images with alt text, extension previews, submit button (disabled), thank-you page, closed/limit/review notes, empty states. English and German.
- Navigation: Back, Next, page select. New viewer command `goToViewPage`; new config mutation `set-view-position` (`viewerScreen`, `viewerPage`) in `S/🎚️config` with Rust, TS, JSON Schema, GraphQL, proto, contract vector, fixtures and oracle entries.
- Page and question conditions are explained in words (`👁️viewer/🚶️walkthrough`, Rust and TypeScript, shared fixtures).
- Render cost: only the shown page is measured and built. Long choice and row lists are split into parts, so all entries are reachable.
- Window title: layout title removed; the window label is "Preview" / "Vorschau".

## Lines in other lanes' files
- `✍️answering/🖼️render`: with `bind: None`, choice lists page by `Answer.offset` without search, no clear, pager, rank-hint or keep-order buttons, signature disabled.
- `🧬️schema/🧪️tests/🪶️consumers/🟦️.ts`: imports the walkthrough test.

## Ran
- `👁️viewer/🧪️tests/🚶️walkthrough` 5 pass (fast-json-patch and Ajv as oracles); `✍️answering/🧪️tests` 8 pass; `testFormsConfig` and `testFormsViewerExtensionInputs` 2 pass through a temporary runner.
- Rust: not compiled, no Rust test run. Nothing served or clicked.

## Open
- Compile and run Rust: viewer unit and integration tests, walkthrough tests, config contract vectors.
- Oracle entry hashes for `set-view-position` were computed by script; the repository's oracle verification was not run.
- Check in the browser that the window label shows as title when the layout title is `None`.
