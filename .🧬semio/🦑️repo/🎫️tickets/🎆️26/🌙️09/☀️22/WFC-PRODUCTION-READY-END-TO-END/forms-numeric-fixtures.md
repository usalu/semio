# Forms numeric fixtures and choice immutability

Restored the missing answer-input and authoring-default vectors using the existing precision contract: integers beyond JavaScript safe precision, signed and unsigned 64-bit bounds, overflow refusal, an ordinary decimal and an empty default. The existing authoring suite exposed that choice renaming changed the original parsed input. `✏️editor/❓️questions/🟦️.ts` now clones the input before parsing and editing it.

Both complete focused suites passed: 14 tests and 134 assertions, including the existing shared choice vectors and fast-json-patch oracle. No native build ran.
