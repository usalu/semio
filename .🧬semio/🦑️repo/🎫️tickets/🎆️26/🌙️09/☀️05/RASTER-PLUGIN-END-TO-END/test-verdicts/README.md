# Verdicts on failing raster tests

`tests-1-failures.md` is the list of failures; do not edit it. Each session writes only its own file here: `colour.md`, `geometry.md`, `content.md`, `build.md`.

One row per failing test:

| Test | Wrong part (code, schema, asset, test, harness) | Cause, with file and line | What changed | Can a user notice it? |
| --- | --- | --- | --- | --- |

A changed expectation needs a second line that shows where the rule changed. Never loosen a limit, delete a check or skip a test to get it green.
