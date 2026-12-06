@capability-norm-ndp-adoption
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: The shared NDP registry is the single source of every nationally determined parameter
  The registry `📜️annex-and-tables/🔖️ndp/🔣️.json` holds the EN recommended and the NA-DE value of every parameter the
  artifacts EN 1990 to EN 1999 use. The independent Python oracle `🐍️.py` reads the registry and the artifact sources
  as text and needs no build.

  Further specification assertions, asserted by the Rust unit tests of the crate and not by the platform adapters:

  @id-ndp-adoption-ids-registered
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Every NDP id an artifact cites is registered
    Given the committed NDP registry and the artifact sources of EN 1990 to EN 1999
    When the string literals "ndp.en199x.…" in the sources are collected
    Then each literal is a registry id or the prefix of registry ids

  @id-ndp-adoption-no-private-lists
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: No artifact keeps a private list of nationally determined parameters
    Given the artifact sources of EN 1990 to EN 1999
    Then no source declares UNVERIFIED_NDP, NDP_REGISTRY, a private ndp module, UNVERIFIED, NDPS or GAMMA_M_TABLE

  @id-ndp-adoption-annex-differences
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Switching the annex changes exactly the expected values
    Given the committed NDP registry
    When the numeric entries whose EN recommended and NA-DE values differ are listed
    Then the list equals the reviewed fixture `🧫️fixtures/🔖️ndp-annex-differences/🔣️.json`
    And every code family EN 1990 to EN 1999 owns registry entries

  @id-ndp-adoption-verified-names-library
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Every verified flag names a third-party library and its version
    Given the committed NDP registry
    Then each verified row and each verified annex in annexStatus cites blue-prints, structuralcodes, groundhog, concreteproperties or sectionproperties with a version

  @id-ndp-adoption-schema-valid
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The registry validates against the schema with a third-party validator
    Given the committed NDP registry and the schema `🧬️schema/🔣️.json`
    When every entry is validated against `NdpEntry` with jsonschema (the Ajv test validates the same bytes in TypeScript)
    Then no entry violates the schema
