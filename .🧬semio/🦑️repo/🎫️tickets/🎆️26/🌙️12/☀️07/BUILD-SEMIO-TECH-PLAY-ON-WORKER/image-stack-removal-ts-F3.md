# F3 notes: ban sweep under library/build

- doctor: deleted `disk-arbitration` probe tests, `diskArbitration` policy/schema/facts, Rust analysis block and the `storage.image-detached*` rules/remedy ids; dropped 5 fixture cases + oracle twins, one redaction string, one loader-backing row; README en/de trimmed. `policy.json` of preflight was reformatted (not round-trip).
- preflight: `hdiutil` removed from darwin tool lists, texts, fixtures, matrix pool, remedy tests.
- witness: `hdiutil info -plist` host probe removed from schema; tests use `sysctl`/`sw_vers`.
- test-file: system need `hdiutil` replaced by `sw_vers`; checkout-test, process-tree, profile, guard tests adjusted.
- fixtures/tests: `fixed.dmg`, `*.dmg`, `.sparsebundle` renamed to neutral names (cas, land, resident, fleet-status, fleet-collect, inputs).
- ci-report suites: texts rewritten for directory storage.
- Left for others: repo README.md hits, `nx-bounded-image` suite text.
