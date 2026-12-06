@capability-norm-path-budget
@no-oracle-norm-repository-source-laws
@comparison-ordered-json-v1
Feature: No path of the norm plugin exceeds the byte budget
  Two independent walkers measure every path below the norm plugin as UTF-8 bytes relative to the repository root; the budget keeps headroom below the 256 character repository limit. The Python adapter `🐍️.py` needs no build.

  @id-path-budget-holds
  @level-quick
  @mode-conformance
  @seed-1
  Scenario: No path exceeds 240 bytes
    Given the committed norm plugin tree
    When every path is measured as UTF-8 bytes relative to the repository root
    Then no path exceeds 240 bytes
