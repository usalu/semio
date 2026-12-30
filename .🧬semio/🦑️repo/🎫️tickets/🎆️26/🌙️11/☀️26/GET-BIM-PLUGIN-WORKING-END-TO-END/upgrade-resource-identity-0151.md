# Upgrade candidate-only resource identity — 01:51 UTC

The upgrade assertion now requires an actual resource URL with the same origin as the union host and a nonempty pathname beneath a candidate release tree absent from the pinned selected old cohort (`committedTrees` or `currentTrees`). Root names are normalized for case/NFC and optional surrounding slashes before comparison; query/fragment text is never used. Empty candidate-only sets, a shared old tree, a foreign origin, a matching query string or a similarly prefixed root cannot establish the upgrade. Existing compact receipt/ETag verification and physical candidate handling remain unchanged.

Test-first missing-helper failure `20261230T015041659Z-1647-gfouto`. The final real-compact/physical/both-union-cohort/adversarial identity suite passed 6 tests/33 assertions (`20261230T015126910Z-6915-n9azmn`), including four neutral pathname vectors independently checked with SQLite. No browser, candidate release, build, Pages, product source or stage operation was performed.

- `site/upgrade.mjs`: `50237c8eed57e312947967d48ef4f9da56415548efe66d46a7cf324494fb03f3`
- `site/upgrade-release.mjs`: `6489e391ec0657c115dfcf74aa09ac0790f55972a5049bd73e1e7caf2b3f8a2d`
- `site/upgrade-release.test.ts`: `3add09a3acd0a40ca61efc28721ffdb328c270419da2abc95c6128a1e849872a`
- `site/upgrade-resource-vectors.json`: `19356ac5efeee80f85ad9c869c7f2652426ac9010d68f2ba70bd0e565e53e9e0`
