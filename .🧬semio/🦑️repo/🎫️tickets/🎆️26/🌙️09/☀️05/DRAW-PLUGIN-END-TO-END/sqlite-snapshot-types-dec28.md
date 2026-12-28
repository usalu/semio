# Draw SQLite snapshot type verification

- Exposed the existing neutral format-step reader through both framework TypeScript package entries.
- Encoded and decoded typography weight as a Binary64 model word with the SQLite integer representation; narrowed optional typography before accessing members.
- Added a typography round-trip test using independent SQLite to inspect stored values.
- Focused strict TypeScript check via repo tools exec --light tsc: passed.
- SQLite snapshot suite via repo tools exec --light bun: 9 passed, 0 failed.
- repo typecheck and repo test-file did not complete during the focused verification and were cancelled; the sealed graph query was unavailable on this host.
