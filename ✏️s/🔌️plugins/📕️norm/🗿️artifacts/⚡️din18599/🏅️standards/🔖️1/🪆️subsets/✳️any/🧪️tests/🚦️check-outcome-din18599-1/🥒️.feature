@capability-din18599-1-evaluate
@oracle-din18599-1-check-outcome
@comparison-numerical-v1
Feature: DIN V 18599 check outcome of committed documents
  A committed document is evaluated by the production report and by the independent energy balance `../../🔮️oracles/⚖️compliance/🐍️.py`, which computes the value and the limit of a check from the document alone. Each row names one check id, its status and its utilisation: fail above 1; up to 1 a statutory limit stays unverified until the registry holds its numbers as verified.
  The before-snapshot is the `demo` example. Raising its thermal-bridge surcharge from 0.03 to 0.15 W/(m²·K) lifts the specific transmission heat loss from 0.239 to 0.359 W/(m²·K) and past the reference building's 0.342 W/(m²·K), so the check turns from unverified to fail; the browser route of this norm makes the same edit.
  The document `0️⃣️stated-zeros/🏠️stated-house` states that its missing storage loss is meant, so no entry stays open. Its primary energy exceeds the comparison value, but the reference plant of the model is incomplete, so this never decides. `0️⃣️stated-zeros/🏢️mixed-office` states one loss without a reason and another not at all, so the entries stay open, and it states a hot-water demand that is not 0, which fails.

  @id-check-outcome
  @level-quick
  @mode-differential
  Scenario Outline: <check> reports <status> on <fixture>
    Given the committed document <fixture>
    When the check "<check>" is evaluated
    Then its status is "<status>" with utilisation <utilisation> within relative tolerance <tolerance>
    Examples:
      | id | fixture | check | status | utilisation | tolerance |
      | open-01 | shared://🧬️mutations/🌉change-delta-u-wb/✅apply/🔣️.before.json | din18599.geg.ht-prime | unverifiedBasis | 0.698314416 | 1e-6 |
      | fail-02 | shared://🧬️mutations/🌉change-delta-u-wb/✅apply/🔣️.after.json | din18599.geg.ht-prime | fail | 1.04874277 | 1e-6 |
      | info-03 | shared://0️⃣️stated-zeros/🏠️stated-house/🔣️.json | din18599.2.zero-entries | info | 0 | 1e-6 |
      | open-04 | shared://0️⃣️stated-zeros/🏠️stated-house/🔣️.json | din18599.geg.qp | unverifiedBasis | 1.15572038 | 1e-6 |
      | open-05 | shared://0️⃣️stated-zeros/🏢️mixed-office/🔣️.json | din18599.2.zero-entries | unverifiedBasis | 0 | 1e-6 |
      | fail-06 | shared://0️⃣️stated-zeros/🏢️mixed-office/🔣️.json | din18599.1.statedZero.1 | fail | 1 | 1e-6 |
