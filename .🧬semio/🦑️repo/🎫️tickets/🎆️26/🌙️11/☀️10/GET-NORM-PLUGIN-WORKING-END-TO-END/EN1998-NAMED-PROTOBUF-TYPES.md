# EN 1998 named Protobuf types

The shell wire test previously used an isolated message. The independent protobufjs resolver exposed that the full root schema could not resolve `DeGroundCombo`; both root and snapshot Protobuf twins referenced 18 omitted enums, and the snapshot also omitted the referenced case row and its two nested records.

The canonical root and snapshot schemas now select Protobuf for each referenced enum and assign the same explicit numbers to members in both twins. Existing Protobuf declarations are byte-identical. The snapshot case row and its numeric and text records reuse the root's field numbers and double precision. Only these declarations were added to the generated Protobuf twins.

The full-file test failed before the repair in run `20261213T195310548Z-61678-w45b4l`. After regeneration, the test resolved every type in both twins and verified full root message wire round-trips for nested case records and shell evidence, existing artifact field numbers 1 through 24 and the zero-based ground-combination wire mapping. The joint Protobuf, TypeScript, Ajv and GraphQL witnesses passed 4 tests with 87 assertions in `20261213T195400509Z-62222-2d5bcd`.

[Protobuf field numbering rules](https://protobuf.dev/programming-guides/proto3/#assigning-field-numbers)
