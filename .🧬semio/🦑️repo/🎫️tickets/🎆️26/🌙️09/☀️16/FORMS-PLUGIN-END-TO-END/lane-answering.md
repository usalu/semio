# Lane answering (Try, Fill, shared answering module, answer commands), 22:12

## Done (Rust: written, not compiled)
- Shared `S/✍️answering` (core, TS twin, renderer): every kind, page flow, review, closed/limit/thank-you, errors after touch or refused Next/Submit. Viewer reuses `render_question` with `bind: None`.
- Text, long text, email, url, phone and "other" are native inputs, commit on blur/Enter, long values as a paged body; max length and placeholder passed.
- Double submit: a pending response blocks Submit; "Send again" reuses its id. Submit runs in turns of 50 questions with progress and cancel.
- Answers persist in window config (`seenJson`, `answersJson`), without file contents (the user is told). Reworded or removed questions are listed before submit and must be acknowledged.
- A commit by someone else no longer invalidates an answer being entered (base revision removed from the continuation).
- Focus: `render::focus_node` sets text data attribute `focusToken`; React `TextView` focuses it once per token (page title, first problem, review, submitted).
- `setTryValue` wire and retained raw bound raised to 1,114,112 with an own command producer in `play-app`.
- Lines in other lanes' files: `args-bridge` (long committed text to `text`), `retained-commands`, `play-app`, submit and try-window tests.

## Ran
- answering TS suite 8 pass; set-try-value and window config suites 4 pass (temporary runner); TextEditor value-source suites 13 pass (my earlier change there is reverted); Interpreter "interpreted input kinds" 5 pass, the focus test failed before the change.
- Rust: not compiled, no `cargo test`. New Rust laws (answering, submit retry and turns, concurrent commit) have never run.
- Browser: nothing.

## Open
- Files above 512 KB are refused at the field. 3 MB needs more than a bound: a store mutation and a transient publication are capped at 1 MiB, so file bytes need their own chunked events (model, codecs) and per-chunk transient mutations.
- Layout titles "Fill Form"/"Responses" stay English: `NamedLayout.label` must become `LocalizedLabel` (Rust struct and builder, about 13 constructors, wgpu shell, TS types and display panel). Not started.
- Blur commit followed directly by Next may validate before the answer is applied (two-step continuation). Needs a browser check.
- A second refusal on the same page with the same problem count does not move focus again.
- wgpu renderer ignores `focusToken`.
- `maximum` of one long text is bounded by the model's 100,000 characters.
