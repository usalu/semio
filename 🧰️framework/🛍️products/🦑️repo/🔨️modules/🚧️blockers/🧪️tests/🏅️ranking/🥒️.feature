@capability-repo.blockers.ranking
@oracle-jsonschema-repo-blockers
@comparison-ordered-json-v1
Feature: Blockers are ranked by status, priority and weighted score
  The list orders blockers by status (open, accepted, deferred, duplicate, rejected, resolved),
  then by priority with untriaged last, then by score descending, then by id. The score is the
  severity weight (blocking 9, degrading 3, friction 1) times one plus the confirmations, times the
  number of distinct origins, times 1.5 for a fleet scoped suggestion, times a decay with a half-life
  of 72 hours measured from the last occurrence. The model in `🔮️oracles/🐍️.py` restates the
  formula and the order.

  @id-list-is-ranked
  @level-fundamental
  @mode-differential
  Scenario: Every row, score and filtered listing equals the oracle
    Given the ranking script of shared://📥️scenarios.json
    When the implementation applies it and lists with every query at the scenario time
    Then the rows, the ids, the scores (to six decimals) and the order equal the oracle
