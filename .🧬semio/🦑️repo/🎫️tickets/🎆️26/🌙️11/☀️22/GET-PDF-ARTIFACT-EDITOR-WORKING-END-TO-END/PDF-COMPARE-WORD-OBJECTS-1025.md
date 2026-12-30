# Compare word ownership

A tokenized text object now supplies one shared identifier to all its words. Comparison keeps that owner alive through alignment. Stable identifiers are copied only for report anchors, where the report already needs independently owned strings. Word matching, localized excerpts and the report wire shape are unchanged.

The exact mounted tokenizer and report anchor code were checked with an eight-word neutral Unicode fixture, SQLite source selection and the JavaScript Unicode white-space matcher. The pre-change native witness stored sibling word identifiers in separate allocations (20261228T102434499Z-14356-i985ll). The updated witness verified shared allocation within each object, distinct owners, exact text and anchors, and ownership after the temporary page model was dropped (20261228T102502590Z-16429-54te2z). The six standalone alignment tests passed in 20261228T102502590Z-16430-yjrzi0. Full package and browser runs remain outstanding.
