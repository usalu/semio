@capability-print-io-ownership
@oracle-ajv
@comparison-ordered-json-v1
Feature: Print chart codecs live in the I/O representation, never in the semantic owners
  Chart mutation and snapshot schemas own only semantic declarations. Text and binary codecs belong to their I/O representation and relational SQLite codecs to SQLite I/O.
  A semantic owner file mounts no codec, no SQLite export and no artifact DSL or pack implementation. An I/O owner path lies below the I/O root, is a Rust or TypeScript source and exists.
  The reference is a JSON Schema: a negated pattern for the semantic side and a path pattern for the I/O side, both evaluated by ajv.

  @id-semantic-and-io-owners
  @level-quick
  @mode-differential
  Scenario: The ownership boundary matches the independent JSON Schema verdict
    Given the committed ownership fixture shared://🏛️ownership/🔣️.json
    Then every semantic owner is free of codec mounts and every I/O owner is an existing source below the I/O root
