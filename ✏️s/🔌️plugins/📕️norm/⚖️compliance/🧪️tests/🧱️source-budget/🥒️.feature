@capability-norm-source-budget
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: Every crate stays inside the source boundary
  Every Cargo crate under the norm plugins stays inside 32 files, 262144 bytes and 4000 lines of its module closure (`mod`, `#[path]`, `include_str!`; `cfg(test)` code excluded). The Python adapter `🐍️.py` measures the closure as text and needs no build; its synthetic crates pin the warning band and the embedded document rule.

  @id-source-budget-holds
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: No crate exceeds a limit
    Given the committed norm crates
    When the module closure of every crate is measured
    Then no crate exceeds a limit

  @id-source-budget-warns-and-passes
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: A crate above 85 percent of a limit warns and still passes
    Given a crate above 85 % of a limit
    When the check runs
    Then it prints a warning for the crate and still passes

  @id-source-budget-counts-embedded-documents
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: An embedded showcase document counts toward its crate
    Given a crate that embeds a showcase document with include_str
    When the module closure of the crate is measured
    Then the bytes and lines of the document count toward the crate, so a showcase fixture lives in its own crate and is written compact
