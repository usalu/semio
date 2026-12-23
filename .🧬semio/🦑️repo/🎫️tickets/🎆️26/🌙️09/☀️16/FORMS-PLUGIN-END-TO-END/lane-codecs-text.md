# Lane codecs-text

## Done
- JSON Schema: definition (all new fields, `not/greater/less/contains`, step condition, x-semio-ui), validation (codes, `bound`), response answer-shape `$defs`, mutations union, diff (page/form slots); fixed undeclared `number` widgets in `change-block-field` and `change-form-setting`.
- GraphQL and proto under `S/🧬️schema`: new fields, expressions, both events, `beforeId`, `expected`, `restore`.
- TS JSON transport: diff decoder rewritten (refused `steps` and page fields before), `change-block-field` takes `expected`, new decoders for `changeStepCondition`, `changeFormSetting`.
- Op text (Rust): rewritten as `verb field=value ...` over the event's JSON projection, octets `b"hex"`, errors with line and column; covers every field and both new events. Old junk `📖️mutations.grammar.semio` removed.
- `.forms` parse errors: preamble line counted; invariant errors point at the repeated id or the section.
- Op grammars (.grammar.semio, .ebnf, .g4) rewritten for the new line format.
- Shared fixture `S/🧪️tests/🧫️fixtures/🔬️contract/🔤️text/🔣️.json`; test added to `ts-tests.sh`.

## Ran
- `ts-tests.sh codecs-text S/🚪️io/📝️text/🧪️tests/🔣️schemas/🟦️.ts`: 17 pass, 0 fail (oracles Ajv, graphql, fast-check).
- Templates test: 6 pass (before the later schema edits).

## Not run
- All Rust: written, not compiled. New tests: `📝️text/🧬️mutations/🧪️tests/🔬️unit` (now mounted: round trip, grammar recognizer, octets, columns) and three in `📝️text/📸️snapshot/🧪️tests/🔬️unit` (every field round trip, empty optionals, line/column).

## Open
- `.forms` document grammars (`📝️text/📸️snapshot` .grammar.semio/.ebnf/.g4) still describe the old layout; follow `💾️binary/📸️snapshot/📦️pack/🧬️records`.
- Diff text grammar still says no codec exists (it is JSON); diff parse errors still report 1:1; JSON diff text loses octets.
- `testFormsMutationSchemas`, `testFormsValidation`, change-block-field oracle run only through my test file (owner test-registration).
