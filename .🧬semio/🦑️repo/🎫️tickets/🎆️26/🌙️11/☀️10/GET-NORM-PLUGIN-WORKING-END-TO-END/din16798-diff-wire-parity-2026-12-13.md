# DIN 16798 Diff Wire Parity

Run 20261213T085627011Z-15754-p0d7ss failed two independent wire tests because the diff reader rejected envelopePressureTest and steadyPressure as nonmembers. The sparse Rust diff, GraphQL and Proto already owned those records and their clear flags. The JSON diff schema and TypeScript reader lacked all six evidence and clear fields. Immutable e6135d retained the same incomplete JSON/TypeScript, so it was not a complete recovery source.

The schema now admits the three existing snapshot evidence shapes and nullable boolean clear flags. The TS reader uses the existing snapshot readers and matches the sparse diff defaults. Schema SHA-256 changed from 139193e881324fab55f2315149f81a6dd59657b1a147494d7ded469a98455835 to 48d27e1cc051ba0e2e7c0f1f730d4aad1c72d7bb2c5157501000733a5f6ee819; TS SHA-256 changed from 7a776229ae840bd497895135dc0fce68f1b7b558a5c9a6e7a7c9825c4da36c27 to f39a3e43b456f587d172fbd829e170e1d9bc6cbb1fca640065c2165af8a74d65. The existing SQLite suite gained independent Ajv positive and negative checks of the diff contract.

Managed focused run 20261213T085858645Z-18634-hsa1s8 passed 53 tests and 324 assertions, including both formerly failing wire cases and the new Ajv checks. This does not claim the other unrelated broad-run failures were resolved.
