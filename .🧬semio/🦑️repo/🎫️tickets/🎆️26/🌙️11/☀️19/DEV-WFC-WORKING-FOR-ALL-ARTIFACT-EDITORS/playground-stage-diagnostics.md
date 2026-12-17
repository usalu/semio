## Playground Stage Diagnostics

The stage child now renders typed repository refusals using the existing selected-language notice policy and refusal exit codes. Other exceptions retain their original stack handling. A focused source-admission refusal test checks English, German, no language selection, interpolated values, and ordinary exception stacks.

`repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/isolation.test.ts -t "the stage renders source admission refusals"` passed one test and 13 assertions. The repo test-file operation waited on infrastructure and was stopped after this equivalent lightweight check. The test exercises the boundary formatter, not a complete spawned source-admission failure.

The full light `isolation.test.ts` suite passed 9 tests and 81 assertions (run `20261216T074841001Z-96867-kqczlh`), including its real child-process launch test.
