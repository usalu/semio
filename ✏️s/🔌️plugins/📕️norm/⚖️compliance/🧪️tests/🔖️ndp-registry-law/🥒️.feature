@capability-norm-ndp-registry-law
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: A verified NDP row never carries a contradicting note and never cites a foreign code family
  The registry `📜️annex-and-tables/🔖️ndp/🔣️.json` is read as text by the independent Python oracle `🐍️.py`.

  @id-ndp-registry-law-notes
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: A verified row carries no contradicting note
    Given the committed NDP registry
    When the notes (specRef, asWritten, evidence) of every verified row are scanned for the markers "contradicts", "differs", "disagree", "should be", "TODO", "FIXME" and "?"
    Then no verified row contains a marker
    And a row whose asWritten value differs from its recommended value is not verified

  @id-ndp-registry-law-sources
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: A row never cites a foreign code family
    Given the committed NDP registry
    When the source document of each row is compared with the row code and the row id prefix
    Then the id prefix equals the code and the document names the same EN number or is a product standard of that family

  @id-ndp-registry-law-crates
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: The table codegen keeps the registry crates
    Given the committed NDP registry
    When the codegen plans the tables of every row
    Then it adds, deletes and renames no table crate
    And every table crate is named after a norm artifact and linked by the registry manifest
    And every table crate imports exactly the row constructors it calls
