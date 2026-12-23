# 📖️ Dictionary extension

## State

Code, translations, fixtures and tests are written. **Nothing has been compiled or run.** My Rust build and TypeScript run were still waiting for machine capacity when I cancelled them (`build-queue-rule.md`). The code was only reviewed by reading it against the SDK, engine and JSON signatures.

## Operators (38, ids `dictionary.<name>`)

| group | operators |
|---|---|
| Create | `pack`, `create`, `fromLists`, `fromPairs` |
| Read | `unpack`, `get`, `getOr`, `has`, `keys`, `values`, `entries`, `size`, `getPath`, `hasPath`, `find` |
| Change | `set`, `remove`, `setPath`, `removePath`, `rename`, `pick`, `omit`, `merge`, `mergeDeep`, `sortKeys`, `mapKeys` |
| Compare | `equal`, `difference`, `applyDifference` |
| Tables | `toTable`, `fromTable`, `column`, `whereEquals`, `joinBy` |
| Convert | `toJson`, `fromJson`, `toCsv`, `fromCsv` |

`pack`, `unpack`, `get`, `set`, `remove`, `has`, `size` finish in one call. The other 31 run as one `OperatorJob` (input read in slices of 256, progress, cancellation).

## Conventions

- **Paths:** segments separated by `.`; `\.` is a dot inside a key, `\\` a backslash, `\0` the empty key; the empty path is the root; list indices are written `0`, `1`, …; writing creates a list before segment `0`, otherwise a dictionary.
- **Difference:** `{added:[{path,value}], removed:[{path,value}], changed:[{path,before,after}]}`; `applyDifference` refuses a dictionary that does not fit.
- **Key order:** a dictionary always iterates in code point order, so `sortKeys` returns ordered key and value lists.
- **`create`:** ports are read in pairs (name, value); an unpaired port is refused.
- **Any-value inputs** use cardinality `ZeroOrOne`, so that a list is not mapped item by item. This assumes the evaluator only lifts "exactly one" inputs; verify.
- **CSV:** lines end in LF; quoted fields are never typed; numbers with a leading zero stay text.

## Extension mechanism

Switched to `extension_manifest` and `flow_extension_topic` (`core-extension-registry.md`). No app names, one topic contribution. Translations have en and de for name, summary, group and channels. No controls, displays, conversions or templates are declared (`members` is empty).

## Tests

- `🧪️tests/🧫️fixtures/🔣️.json`: 154 rows over all 38 operators, 50 of them refusals.
- `🧪️tests/🔬️unit/🦀️.rs`: 8 tests (rows in one call and across job turns, progress, cancellation, large JSON, unchanged inputs, metadata and translations, manifest).
- `🧪️tests/🔬️extension-guest-standalone/🦀️.rs`: 1 bundle test, updated for the single topic.
- `🧪️tests/🔬️oracle/🟦️.ts`: the same rows against lodash and d3-dsv.

## Files

All in `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/`:

- `🦀️.rs`
- `🌳️model/`, `⏱️retained/`, `🏗️create/`, `🔍️read/`, `✏️change/`, `⚖️compare/`, `🧮️table/`, `🔁️convert/` (`🦀️.rs` each, new)
- `🌐️translations/🔣️.json`
- the four test files above
- `📦️packages/🦀️rust/Cargo.toml` (`semio-framework-job`, plus `testkit` for tests; description)

Outside that folder: `ext-harness/dictionary/Cargo.toml` in this ticket got the same two `semio-framework-job` lines. `ext-harness/generate.py` may overwrite it.

## Open

- Compile and run all Rust and TypeScript tests (combined runs of the main session), then fix errors.
- `🧩️component/🔣️.json` and `🛂️.descriptor.semio` are still the old ones until the build regenerates them.
- Possible next step: declare `choice` controls for `within`, `mode`, `order`, `case`, the join mode and the CSV separator.
