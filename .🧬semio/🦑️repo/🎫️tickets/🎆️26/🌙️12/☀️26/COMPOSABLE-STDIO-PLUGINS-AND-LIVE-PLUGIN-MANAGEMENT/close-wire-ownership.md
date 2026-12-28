# Backbone close wire owner

The missing TypeScript owner now defines the closed prepare-close and close-receipt schema, types and parser. Shared neutral vectors cover both variants, three statuses, optional/null Space, empty identities, invalid casing, missing status and unexpected fields. TypeScript tests compare against Ajv and pass the same messages through the actual backbone worker codec.

The Rust `CloseWireV1` now uses explicit camelCase variant fields and denies unknown fields. Its former container-only rename changed variant names but left named fields snake_case; this did not match the TypeScript worker convention. A Rust test reads the same vectors, validates acceptance and compares canonical values with serde_json; it is added but has not run because no additional Cargo job was launched.

Both direct TypeScript close-wire tests passed. The full protected credential-delivery suite, previously blocked on this missing import, now imports and all seven direct tests pass.
