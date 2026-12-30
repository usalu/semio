@capability-din16798-1-evaluate
@oracle-din16798-1-compliance-independent
@comparison-numerical-v1
Feature: DIN EN 16798 check outcome of committed documents
  A committed snapshot of the mutation fixtures is evaluated by the production report and by the independent closed forms of `../../🧬️schema/🧪️tests/⚖️compliance/🐍️.py`: the design outdoor air flow of method 1 is the sum of the flow per person and the flow per floor area, and it is never below the hygienic minimum of 4 l/s per person.
  The utilisation of a minimum is the required value over the supplied value; at most 1 passes, above 1 fails. The compliant office supplies exactly its required 1008 m³/h for 20 persons on 200 m²; 24 persons require 1108.8 m³/h.
  A missing input never passes: the document `missing-inputs` records 0 for the CO₂ concentration, the floor area and the specific fan power, and each check that rests on one of them is unverified.
  A met limit without a confirmed source never passes: the airflow, the category limits of the predicted vote and the class limit of the specific fan power are registry rows nobody has read in the standard yet, and the draught rate is only an estimate while the local air temperature is not recorded. A comparison of recorded values without a confirmed clause, or with a reference this repository assumed, is informative and has no utilisation.

  @id-check-outcome
  @level-quick
  @mode-differential
  Scenario Outline: <check> reports <status> on <fixture>
    Given the committed document <fixture>
    When the check "<check>" is evaluated
    Then its status is "<status>" with utilisation <utilisation> within relative tolerance <tolerance>
    Examples:
      | id | fixture | check | status | utilisation | tolerance |
      | open-route-1 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-1.vent.zone-office | unverifiedBasis | 1 | 1e-6 |
      | fail-route-2 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.after.json | din16798-1.vent.zone-office | fail | 1.1 | 1e-6 |
      | unverified-missing-3 | shared://🚦️check-outcome/missing-inputs/🔣️.json | din16798-1.co2.zone-office | unverifiedBasis | 0 | 1e-6 |
      | unverified-missing-4 | shared://🚦️check-outcome/missing-inputs/🔣️.json | din16798-1.vent.zone-office | unverifiedBasis | 0 | 1e-6 |
      | unverified-missing-5 | shared://🚦️check-outcome/missing-inputs/🔣️.json | din16798-3.sfp.vent-central | unverifiedBasis | 0 | 1e-6 |
      | open-limit-6 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-3.sfp.vent-central | unverifiedBasis | 0.76 | 1e-6 |
      | open-input-7 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-1.draught.zone-office | unverifiedBasis | 0.456704956 | 1e-6 |
      | informative-8 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-3.capacity.vent-central | info | 0 | 1e-6 |
      | informative-9 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-5-1.fan-flow.vent-central | info | 0 | 1e-6 |
      | informative-10 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798.zone.ventSystem.zone-office | info | 0 | 1e-6 |
      | open-limit-11 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-1.pmv.summer.zone-office | unverifiedBasis | 0.200805283 | 1e-6 |
      | open-limit-12 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-1.ppd.summer.zone-office | unverifiedBasis | 0.52087693 | 1e-6 |
      | assumed-13 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-3.hr.vent-central | info | 0 | 1e-6 |
      | assumed-14 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-3.filter.vent-central | info | 0 | 1e-6 |
      | assumed-15 | shared://🧬️mutations/👥️change-zone-occupants/✅apply/🔣️.before.json | din16798-5-1.setback | info | 0 | 1e-6 |
