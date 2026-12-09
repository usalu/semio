# Oracle registry: `packages` was a string

Symptom: every `repo test` of a TypeScript test failed in the parity phase with `undefined is not an object (evaluating 'linked.package.length')` in `oracleLinkedPackages`.

Root cause: the data entry `tui-rows-fast-check` in `🧰️framework/🔨️modules/🖱️ui/🔮️oracles/🔣️.json` declared `"packages": "https://fast-check.dev"`. `packages` is an array of `OracleLinkedPackage` (schema `OracleRegistryEntry.packages`, TS `OracleEntry.packages`); the string was iterated per character, so each element lacked `package`. The URL was a stray homepage; the entry already carries `homepage`.

Fix: removed the stray `packages` line. The shape did not change, so reader and schema stay as they are.

Validation: `contributionSchemaProblems` validates every oracle record against `OracleRegistryEntry`, which types `packages` as an array, so the entry is reported as a contribution problem. The parity baseline loader reads the raw entries before those problems are surfaced, which is why it crashed first.
