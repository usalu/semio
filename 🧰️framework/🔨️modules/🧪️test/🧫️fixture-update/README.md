# 🧫️ Fixture update mode / Fixture-Aktualisierungsmodus

**EN.** A test never writes a tracked file in a normal run. It compares its output with the committed fixture; a fixture that would change fails the test with a diff (path, sizes, line counts, short hashes, first differing line). Fixtures change only in the update mode, switched on by exactly one environment variable that every tool passes through:

```sh
SEMIO_FIXTURES_UPDATE=1 repo test-file <file> --language=en
```

Any other value, or no value, is a normal run. A bless run of the source snapshot (`📸️snapshot/🥂️bless`) uses the same switch to publish rewritten fixtures to the live tree.

- TypeScript: `expectFixtureV1(path, content)` from `./🟦️.ts`.
- Rust: `semio_framework_test_fixture_update::expect_fixture(path, bytes)` from the crate `semio-framework-test-fixture-update` (`./📦️packages/🦀️rust`, module `./🦀️.rs`), a dev-dependency of only the tests that hold fixtures.
- Python: load `./🐍️.py` by path (`importlib.util.spec_from_file_location`) and call `expect_fixture(path, text)`.

The guard (`fixtureGuardTreeV1`, test `./🧪️tests/🟦️.ts`) scans every test source and fails on a write into the test's own source location outside these helpers, and on any private update switch (an environment name such as `*_GOLDEN_WRITE`, `*_REGEN*`, `*_BLESS`, or a `--write`-style flag that gates such a write). The schema is `./🔣️.json`; texts are in `./📖️texts/🔣️.json`.

**DE.** Ein Test schreibt in einem normalen Lauf nie eine versionierte Datei. Er vergleicht seine Ausgabe mit der eingecheckten Fixture; eine Fixture, die sich ändern würde, lässt den Test mit einem Diff scheitern (Pfad, Grössen, Zeilenzahlen, kurze Hashes, erste abweichende Zeile). Fixtures ändern sich nur im Aktualisierungsmodus, den genau eine Umgebungsvariable einschaltet, die jedes Werkzeug durchreicht: `SEMIO_FIXTURES_UPDATE=1`. Jeder andere oder kein Wert ist ein normaler Lauf; ein Bless-Lauf der Quelltext-Momentaufnahme nutzt denselben Schalter. Helfer: `expectFixtureV1` (TypeScript), `expect_fixture` (Rust: Crate `semio-framework-test-fixture-update`, nur als Dev-Abhängigkeit der Tests, die Fixtures halten; Python). Die Wache scannt alle Testquellen und scheitert an Schreibzugriffen in den eigenen Quellort ausserhalb dieser Helfer und an privaten Aktualisierungsschaltern.
