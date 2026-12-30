@capability-din4108-1-evaluate
@oracle-din4108-1-check-outcome
@comparison-numerical-v1
Feature: DIN 4108 check outcome of committed documents
  The demo document of the route is evaluated before and after the insulation of its north wall shrinks from 140 mm to 5 mm, by the production report and by the independent envelope oracle `../../🔮️oracles/⚖️compliance/🐍️.py`.
  The thinner wall lowers the temperature factor f_Rsi = 1 - R_si / R_T (R_si = 0.25 m2K/W) from 0.946 to 0.672, below the 0.70 of DIN 4108-2 6.2 at 20 C and 50 % relative humidity, so the mould criterion turns from a met comparison to fail. A met comparison is unverifiedBasis, because the 0.70 and its climate are not confirmed in print. The utilisation is the required over the achieved factor.
  The third document records a conductivity of 0 for the insulation of the north wall. No resistance follows from it, so the criterion fails with utilisation 1 instead of passing with f_Rsi = 1.

  @id-check-outcome
  @level-quick
  @mode-differential
  Scenario Outline: <check> reports <status> on <fixture>
    Given the committed document <fixture>
    When the check "<check>" is evaluated
    Then its status is "<status>" with utilisation <utilisation> within relative tolerance <tolerance>
    Examples:
      | id | fixture | check | status | utilisation | tolerance |
      | open-01 | shared://🧬️mutations/📏️change-layer-thickness/✅apply/🔣️.before.json | din4108-2.frsi.wall-north | unverifiedBasis | 0.740053526 | 1e-6 |
      | open-02 | shared://🧬️mutations/📏️change-layer-thickness/✅apply/🔣️.before.json | din4108-2.frsi.roof | unverifiedBasis | 0.729757471 | 1e-6 |
      | open-03 | shared://🧬️mutations/📏️change-layer-thickness/✅apply/🔣️.before.json | din4108-2.frsi.floor-ground | unverifiedBasis | 0.758565737 | 1e-6 |
      | fail-04 | shared://🧬️mutations/📏️change-layer-thickness/✅apply/🔣️.after.json | din4108-2.frsi.wall-north | fail | 1.04178981 | 1e-6 |
      | gap-05 | shared://🚫️input-gaps/🌡️zero-lambda/🔣️.json | din4108-2.frsi.wall-north | fail | 1 | 1e-6 |
      | gap-06 | shared://🚫️input-gaps/🌡️zero-lambda/🔣️.json | din4108-2.frsi.roof | unverifiedBasis | 0.729757471 | 1e-6 |
