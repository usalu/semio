# Schema-Owned Protobuf Numbers

The protobuf twin generators derived enum value numbers and message field numbers from declaration order. Changing that order for a clearer schema and adding fields could therefore change established wire numbers. Shared `QuantityKind` reproduced this for values 12–19. `CheckResult` reproduced it when `evidenceOnly` appeared before the other output properties. Both EN 1997 `SpreadFoundation` projections reproduced it for tags 7–9.

The schema can now declare a complete `x-semio-protobuf-enum-numbers` or `x-semio-protobuf-field-numbers` map. Both the TypeScript and Rust twin renderers use the declared numbers independently of presentation order. They refuse missing, extra, duplicate and invalid numbers before generating a twin. The addressable field-number range and reserved implementation range follow the protobuf language rules. [Protocol Buffers language guide](https://protobuf.dev/programming-guides/proto3/#assigning-field-numbers)

The existing values and tags are declared without changing the current wire projections. The strict generator check reported two identical shared twins, zero style differences and zero drifts in `20261213T191330982Z-28569-kafaxi`. In the same check both EN 1997 `SpreadFoundation` protobuf drifts cleared. EN 1997 still has its aggregate mutation protobuf and two GraphQL findings, plus TypeScript differences outside that restricted run.

The field-number witness failed in all eight cases before the implementation and passed all nine cases after it in `20261213T191330983Z-28570-edu7jm`. It reopens a fixed protobuf byte string with protobuf.js against both declaration orders and tests the strict Ajv annotation oracle for both maps. The independent enum test passed 41 assertions. The native source contains matching witness tests; the native run is pending.

Both native tests passed from the standalone managed harness in `20261213T192101106Z-35081-9jl9a8`. Combined TypeScript field and enum projection tests passed 11 tests and 27 assertions in `20261213T191509489Z-29757-airmlp`. [Native harness details](PROTOBUF-NATIVE-HARNESS.md)
