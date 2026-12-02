# Architect Program XLSX Export Gate

The authored case is `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/📤️export-program-xlsx/🥒️.feature`, with adjacent Rust adapter `🦀️.rs`. The registered repository test-domain invocation, scoped without needing the generated owner project name, is:

```sh
repo run @semio-tech/repo-test-domain:test -- quick --owner-root '✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any' --case '📤️export-program-xlsx'
```

The `test` domain target runs contract then parity; the scenario is `@level-quick`, `@mode-differential`, `@id-export-xlsx`, and uses ordered JSON comparison. The equivalent generated owner's `test` target routes to `cases <owner> quick --case 📤️export-program-xlsx`; its generated project name was not inspected via graph admission. The repository test README and `📜️script.ts` document the selector. The artifact Rust package's `@semio-tech/architect-program-rs:test` is a distinct Cargo package test and is not evidence this differential case ran.

The Rust subject reads `shared://🧬️mutations/🧱️program-element/🌱️create/🌱️creates/📸️snapshot/➡️after/🔣️.json`, decodes the program, serializes both a logical snapshot and production raw XLSX bytes, and requires exactly 70 sheets. The oracle receives the subject's exact bytes and uses calamine 0.36 via `🌎️hub/🧩️compositions/🗄️stdio/🔮️oracles/📦️packages/🦀️rust`; it compares ordered sheet names and non-empty typed cells to the logical projection. This covers the serializer and independent spreadsheet parsing, not an actual editor interaction.

**Input discrepancy:** the URI named in both feature and adapter does not appear under the shared fixture tree in this checkout. The similarly purposed existing path is `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📋️register-row/🌱️create/🧱️program-element-creates-a/📸️snapshot/➡️after/🔣️.json`; no assertion is made that it is interchangeable. Resolve the URI via the host's fixture semantics or fix the authored case before claiming a pass.

No reusable test binary was confirmed: the root `target/debug/deps` was absent, and a no-ignore search of `.cache` found no `export-program-xlsx` host. No Architect `.wasm`, build receipt, or component receipt was found under `🌎️hub/🧩️compositions/🏛️architect` or `✏️s/🔌️plugins/🏛️architect` in the scoped no-ignore filename search. This is not a machine-wide artifact inventory or a freshness proof. No build, test, source change, or graph admission was performed.
