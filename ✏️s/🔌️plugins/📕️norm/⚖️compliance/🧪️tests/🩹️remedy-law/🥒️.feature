@capability-norm-remedy-law
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Every check that can fail or warn names what to change
  A check that can fail or warn tells the engineer what to change. The Python adapter `🐍️.py` scans the Rust sources and the snapshot schemas as text, independent of the Rust kernel; its self test pins the scanner on synthetic construction chains.

  @id-remedy-law-presence
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: No check chain that can fail or warn lacks a remedy or a named post-pass
    Given the committed Rust sources of the norm plugin
    When every check construction chain is scanned
    Then no chain that can fail or warn lacks a remedy or a named post-pass

  @id-remedy-law-self-test
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The scanner classifies synthetic construction chains as expected
    Given synthetic construction chains with and without remedies
    When the scanner classifies them
    Then every verdict matches the expected one

  @id-remedy-law-static
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: Typed remedies, option lists and solver fallbacks obey the static rules
    Given the committed Rust sources of the norm plugin and the snapshot schema of each Eurocode artifact
    When every typed remedy, every empty option list and every solver fallback is scanned
    Then no typed remedy names a text or enum field, every empty option list is an advisory and no fallback value is unreachable
