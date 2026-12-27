# Number input text schema

The focused input constraint test imported a missing schema, also absent in HEAD. The existing transport uses the `numberText` commit marker to preserve raw numeric text. The new draft-07 schema specifies an open object requiring `type: input`, `kind: number` and `commit: numberText`, consistent with the sibling retained-input schema.

The existing Ajv-backed input-constraints test failed before the change because the schema was missing. It now also checks wrong type and kind and accepts additional input fields. The focused Bun test passes: three tests, 29 assertions.
