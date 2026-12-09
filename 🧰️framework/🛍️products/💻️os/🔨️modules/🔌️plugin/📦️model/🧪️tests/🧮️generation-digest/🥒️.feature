@capability-os-plugin-model-generation-digest
@oracle-os-plugin-model-noble-sha256
@comparison-ordered-json-v1
Feature: A component model generation is named by an independent digest of its evidence
  The directory name of a generation is the first 24 hex digits of the SHA-256 of the JSON array of the SHA-256
  digests of its receipt, its sources and its host-guest contract identity, followed by the digests of an
  optional emitter binding and an optional actor image (null when absent). The subject is the owned
  `componentModelGenerationV1` over `node:crypto`; the reference is `@noble/hashes`, a pure TypeScript SHA-256
  that shares no code with the runtime, so a wrong word order or a wrong digest slice cannot agree by accident.

  @id-names-equal-independent-digest
  @level-fundamental
  @mode-differential
  Scenario: Generation names equal the SHA-256 of their receipt
    Given the committed receipts shared://🧮️generation-digest/🔣️.json
    When the generation of every receipt is named with the receipt as its sources and contract
    Then every name equals the first 24 hex digits of the independent digest

  @id-generation-binds-source-evidence
  @level-fundamental
  @mode-differential
  Scenario: A generation binds its exact source evidence
    Given the committed receipts shared://🧮️generation-digest/🔣️.json
    When the sources of a generation change while its receipt and contract stay
    Then the names differ and each equals the independent digest

  @id-generation-binds-contract-identity
  @level-fundamental
  @mode-differential
  Scenario: A generation binds its host-guest contract identity
    Given the committed receipts shared://🧮️generation-digest/🔣️.json
    When one digit of the contract identity changes
    Then the names differ and each equals the independent digest
