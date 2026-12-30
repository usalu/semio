@capability-vdi3805-1-evaluate
@oracle-vdi3805-1-compliance-independent
@comparison-numerical-v1
Feature: VDI 3805 check outcome of committed documents
  The demo document of the route is evaluated before and after its valve gets twice the kvs, by the production report and by the exact-fraction oracle `../../🔮️oracles/🚦️check-outcome/🐍️.py`.
  The kvs curve still ends at 4.5 m3/h, so the utilisation of the endpoint check doubles to 1.9 while every check of the valve keeps its status. The 5 % band and the least kvs per size are unverified rows of the registry of normative values, the course of a curve is a rule of this project; no source has been read for any of them, so a check against them stays open, whether the entry meets them or not.
  The document `📄️forgotten-entries` holds a pump, a valve and a second valve whose size, lower authority limit, curve points and box extent are 0 as if forgotten: every check that would pass only for that reason stays open, and an authority range outside 0 to 1 still fails.
  The document `📄️stated-zeros` states of the same entries that their 0 is meant: the authority limit and the pump head count, the stroke of 0 in the kvs curve cannot be meant and stays open, a broken authority range still fails, and a statement about a curve that does not exist fails.
  The document `📄️blank-and-contradicting` holds entries that seem to agree because both sides are blank, and entries that contradict each other: a product without an id, a system that is a part of itself, a second record 100, 210 or 700 with other values, two connections at one point, a length of 0, a wrong factor to SI, a sheet 0 and a pump whose water takes 147.15 W from a motor of 50 W. None of them passes. That last check is physics, no clause: a motor that is large enough for the water leaves it open, because the losses are not included.

  @id-check-outcome
  @level-quick
  @mode-differential
  Scenario Outline: <check> reports <status> on <fixture>
    Given the committed document <fixture>
    When the check "<check>" is evaluated
    Then its status is "<status>" with utilisation <utilisation> within relative tolerance <tolerance>
    Examples:
      | id | fixture | check | status | utilisation | tolerance |
      | open-01 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.before.json | vdi3805.2.curve.kvsMatch.VLV-50-001.curve-kvs | unverifiedBasis | 0.95 | 1e-6 |
      | open-02 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.after.json | vdi3805.2.curve.kvsMatch.VLV-50-001.curve-kvs | unverifiedBasis | 1.9 | 1e-6 |
      | open-03 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.before.json | vdi3805.2.curve.point.VLV-50-001.curve-kvs.1 | unverifiedBasis | 0.95238095 | 1e-6 |
      | open-04 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.after.json | vdi3805.2.curve.point.VLV-50-001.curve-kvs.1 | unverifiedBasis | 0.47619048 | 1e-6 |
      | open-05 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.before.json | vdi3805.2.kvs.VLV-50-001 | unverifiedBasis | 0.55555556 | 1e-6 |
      | open-06 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.after.json | vdi3805.2.kvs.VLV-50-001 | unverifiedBasis | 0.27777778 | 1e-6 |
      | open-07 | shared://📄️forgotten-entries/🔣️.json | vdi3805.2.kvs.ACT-01 | unverifiedBasis | 0 | 1e-6 |
      | open-08 | shared://📄️forgotten-entries/🔣️.json | vdi3805.2.kvs.VLV-0 | unverifiedBasis | 2.22222222 | 1e-6 |
      | open-09 | shared://📄️forgotten-entries/🔣️.json | vdi3805.2.authority.ACT-01 | unverifiedBasis | 0 | 1e-6 |
      | fail-10 | shared://📄️forgotten-entries/🔣️.json | vdi3805.2.authority.VLV-0 | fail | 1 | 1e-6 |
      | open-11 | shared://📄️forgotten-entries/🔣️.json | vdi3805.2.curve.ACT-01.curve-kvs | unverifiedBasis | 0 | 1e-6 |
      | open-12 | shared://📄️forgotten-entries/🔣️.json | vdi3805.2.curve.point.ACT-01.curve-kvs.1 | unverifiedBasis | 0 | 1e-6 |
      | open-13 | shared://📄️forgotten-entries/🔣️.json | vdi3805.4.qh.PMP-50 | unverifiedBasis | 0 | 1e-6 |
      | open-14 | shared://📄️forgotten-entries/🔣️.json | vdi3805.4.qh.point.PMP-50.curve-qh.2 | unverifiedBasis | 0 | 1e-6 |
      | open-15 | shared://📄️forgotten-entries/🔣️.json | vdi3805.1.geometry.bbox.PMP-50 | unverifiedBasis | 0 | 1e-6 |
      | open-16 | shared://📄️forgotten-entries/🔣️.json | vdi3805.1.geometry.connection.position.PMP-50.0.x | unverifiedBasis | 0 | 1e-6 |
      | pass-17 | shared://📄️forgotten-entries/🔣️.json | vdi3805.1.geometry.connection.position.PMP-50.0.y | pass | 0.5 | 1e-6 |
      | pass-18 | shared://📄️stated-zeros/🔣️.json | vdi3805.2.authority.ACT-01 | pass | 0 | 1e-6 |
      | fail-19 | shared://📄️stated-zeros/🔣️.json | vdi3805.2.authority.VLV-0 | fail | 1 | 1e-6 |
      | open-20 | shared://📄️stated-zeros/🔣️.json | vdi3805.2.curve.ACT-01.curve-kvs | unverifiedBasis | 0 | 1e-6 |
      | open-21 | shared://📄️stated-zeros/🔣️.json | vdi3805.4.qh.PMP-50 | unverifiedBasis | 1 | 1e-6 |
      | pass-22 | shared://📄️stated-zeros/🔣️.json | vdi3805.4.qh.point.PMP-50.curve-qh.2 | pass | 0 | 1e-6 |
      | open-23 | shared://📄️stated-zeros/🔣️.json | vdi3805.2.kvs.ACT-01 | unverifiedBasis | 0 | 1e-6 |
      | fail-24 | shared://📄️stated-zeros/🔣️.json | vdi3805.1.statedZero.5 | fail | 1 | 1e-6 |
      | pass-25 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.before.json | vdi3805.2.authority.VLV-50-001 | pass | 0 | 1e-6 |
      | open-26 | shared://🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.before.json | vdi3805.2.curve.VLV-50-001.curve-kvs | unverifiedBasis | 0 | 1e-6 |
      | open-27 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.products.uniqueId | unverifiedBasis | 0 | 1e-6 |
      | fail-28 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.identity.VLV-A | fail | 1.2 | 1e-6 |
      | fail-29 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.identity.GEN-A | fail | 1.2 | 1e-6 |
      | pass-30 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.identity.SYS-1 | pass | 1 | 1e-6 |
      | fail-31 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.2.sync.VLV-A | fail | 1 | 1e-6 |
      | open-32 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.4.sync.PMP-A | unverifiedBasis | 0 | 1e-6 |
      | open-33 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.7.sync.GEN-A | unverifiedBasis | 0 | 1e-6 |
      | none-34 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.7.sync.SYS-1 | notApplicable | 0 | 1e-6 |
      | open-35 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.records.family..1@2 | unverifiedBasis | 0 | 1e-6 |
      | fail-36 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.accessories.SYS-1 | fail | 2 | 1e-6 |
      | fail-37 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.accessories.SYS-2 | fail | 2 | 1e-6 |
      | pass-38 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.accessories.GEN-A | pass | 0 | 1e-6 |
      | fail-39 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.components.SYS-1 | fail | 2 | 1e-6 |
      | fail-40 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.components.SYS-2 | fail | 2 | 1e-6 |
      | fail-41 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.title.700.GEN-A.de | fail | 1e+06 | 1e-6 |
      | pass-42 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.title.700.SYS-1.en | pass | 1 | 1e-6 |
      | open-43 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.4.qhCurveRef.PMP-A | unverifiedBasis | 1e+06 | 1e-6 |
      | open-44 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.4.qh.PMP-A | unverifiedBasis | 1 | 1e-6 |
      | fail-45 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.2.curve.units.VLV-A.curve-kvs | fail | 1.2 | 1e-6 |
      | open-46 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.geometry.connection.position.PMP-A.0.x | unverifiedBasis | 0 | 1e-6 |
      | open-47 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.geometry.connection.position.PMP-A.1.z | unverifiedBasis | 0 | 1e-6 |
      | open-48 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.geometry.parameter.PMP-A.lengthM | unverifiedBasis | 0 | 1e-6 |
      | pass-49 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.1.geometry.parameter.PMP-A.clearance | pass | 0 | 1e-6 |
      | fail-50 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.0.reserved.GEN-0 | fail | 1 | 1e-6 |
      | fail-51 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.23.record.110.AIR-1.1 | fail | 1 | 1e-6 |
      | open-52 | shared://📄️forgotten-entries/🔣️.json | vdi3805.4.hydraulicPower.PMP-50 | unverifiedBasis | 0.1962 | 1e-6 |
      | open-53 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.4.hydraulicPower.PMP-A | unverifiedBasis | 0 | 1e-6 |
      | fail-54 | shared://📄️blank-and-contradicting/🔣️.json | vdi3805.4.hydraulicPower.PMP-B | fail | 2.943 | 1e-6 |
